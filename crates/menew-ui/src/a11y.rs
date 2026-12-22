//! Accessible names for icon-only buttons.
//!
//! Most toolbar buttons in Menew show only an icon and carry a translated tooltip. Screen readers
//! need an accessible label, so this walks a widget tree and copies the tooltip into the label of
//! every button that has no text of its own. Nothing new to translate: the tooltips already are.

use gtk4::prelude::*;

/// Labels every icon-only button under `root` (and `root` itself) from its tooltip.
/// Returns how many buttons were labelled. Safe to call again: it only sets what is still missing.
pub fn label_icon_buttons(root: &impl IsA<gtk4::Widget>) -> usize {
    let mut count = 0;
    visit(root.upcast_ref(), &mut count);
    count
}

fn visit(w: &gtk4::Widget, count: &mut usize) {
    if is_icon_only_button(w) {
        if let Some(tip) = w.tooltip_text().filter(|t| !t.is_empty()) {
            w.update_property(&[gtk4::accessible::Property::Label(tip.as_str())]);
            *count += 1;
        }
    }
    let mut child = w.first_child();
    while let Some(c) = child {
        visit(&c, count);
        child = c.next_sibling();
    }
}

fn is_icon_only_button(w: &gtk4::Widget) -> bool {
    if let Some(b) = w.downcast_ref::<gtk4::ToggleButton>() {
        return has_no_text(b.label(), b.child());
    }
    if let Some(b) = w.downcast_ref::<gtk4::Button>() {
        return has_no_text(b.label(), b.child());
    }
    if let Some(b) = w.downcast_ref::<gtk4::MenuButton>() {
        return has_no_text(b.label(), None);
    }
    false
}

/// No label, and no custom child other than a plain image (what `icon_name` creates).
fn has_no_text(label: Option<gtk4::glib::GString>, child: Option<gtk4::Widget>) -> bool {
    label.is_none_or(|l| l.is_empty()) && child.is_none_or(|c| c.is::<gtk4::Image>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_only_icon_buttons_that_have_a_tooltip() {
        // Needs a display (a real one, Xvfb or broadwayd); skipped where GTK cannot start.
        if gtk4::init().is_err() {
            eprintln!("no display: skipping");
            return;
        }
        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        let icon_tip = gtk4::Button::builder().icon_name("list-add-symbolic").tooltip_text("Add").build();
        let icon_no_tip = gtk4::Button::builder().icon_name("list-add-symbolic").build();
        let with_text = gtk4::Button::builder().label("Text").tooltip_text("Ignored").build();
        let toggle = gtk4::ToggleButton::builder().icon_name("view-reveal-symbolic").tooltip_text("Show").build();
        let menu = gtk4::MenuButton::builder().icon_name("view-more-symbolic").tooltip_text("More").build();
        for w in [&icon_tip, &icon_no_tip, &with_text] {
            root.append(w);
        }
        root.append(&toggle);
        root.append(&menu);
        assert_eq!(label_icon_buttons(&root), 3);
        // Idempotent: a second pass labels the same three, never more.
        assert_eq!(label_icon_buttons(&root), 3);
    }
}

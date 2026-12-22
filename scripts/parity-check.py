import argparse
from collections import Counter
from pathlib import Path
import re
import sys

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8')

root = Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser()
parser.add_argument('mac', nargs='?')
parser.add_argument('--parity', type=Path, default=root / 'docs/parity.md')
args = parser.parse_args()
mac = Path(args.mac) if args.mac else next((p for p in (root.parent / 'menew', root.parent / 'MeuMenu') if (p / 'Sources').is_dir()), None)
if mac is None or not (mac / 'Sources').is_dir():
    print('Mac repository not found: expected Sources/'); sys.exit(2)
content = args.parity.read_text(encoding='utf-8')
errors = []
for file in sorted((mac / 'Sources').rglob('*.swift')):
    if not re.search(r'(?<![\w])' + re.escape(file.name) + r'(?![\w])', content):
        errors.append(f'Missing Mac file: {file.relative_to(mac)}')
ids = set(); statuses = Counter(); tiers = Counter(); feature_section = False; table = False; awaiting_separator = False; columns = 0
for number, line in enumerate(content.splitlines(), 1):
    if line.startswith('## '):
        feature_section = bool(re.match(r'## .*\(`[^`]+\.swift`', line))
        table = False; awaiting_separator = False
        continue
    if not line.startswith('|'):
        if awaiting_separator: errors.append(f'Line {number}: missing table separator')
        table = False; awaiting_separator = False
        continue
    cells = [c.strip() for c in line.strip().strip('|').split('|')]
    if not feature_section: continue
    if cells == ['ID', 'Feature', 'Mac', 'Linux', 'Tier', 'Notes']:
        awaiting_separator = True; table = False; columns = len(cells); continue
    if awaiting_separator:
        awaiting_separator = False
        if len(cells) == columns and all(re.fullmatch(r':?-+:?', c) for c in cells):
            table = True; continue
        errors.append(f'Line {number}: missing table separator')
    if not table:
        errors.append(f'Line {number}: table row outside a table'); continue
    if all(re.fullmatch(r':?-+:?', c) for c in cells): continue
    if len(cells) != columns:
        errors.append(f'Line {number}: expected {columns} columns, got {len(cells)}'); continue
    ident = cells[0]
    if not re.fullmatch(r'(?:PAL|CLIP|NOTE|CAP|FILE|ACT|SYS|REC|MEM|AI|AGT|SHELL)-\d{2}', ident):
        errors.append(f'Line {number}: missing or malformed ID: {ident!r}')
    elif ident in ids: errors.append(f'Line {number}: duplicate ID: {ident}')
    else: ids.add(ident)
    if len(cells) != 6: errors.append(f'Line {number}: feature table must have 6 columns'); continue
    if cells[4] not in ('R1', 'R2', 'R3', '-'): errors.append(f'Line {number}: invalid tier: {cells[4]!r}')
    statuses[cells[3]] += 1; tiers[cells[4]] += 1
if errors:
    print('\n'.join(errors)); sys.exit(1)
print('Status: ' + ', '.join(f'{k}={v}' for k, v in sorted(statuses.items())) + '; Tier: ' + ', '.join(f'{k}={v}' for k, v in sorted(tiers.items())))

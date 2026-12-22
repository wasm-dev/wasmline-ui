"""Sync shared design-system CSS, brand assets, and design-sync.json into design-h5.

Optional developer helper; Python is not required to serve or use design-h5.
Usage: python3 -I design-h5/sync.py [YYYY-MM-DD]
"""
from datetime import date
import hashlib
import json
from pathlib import Path
import re
import shutil
import sys

ROOT = Path(__file__).resolve().parent.parent
DESIGN_DIR = ROOT / 'web' / 'src' / 'design'
UI_INDEX = ROOT / 'web' / 'src' / 'components' / 'ui' / 'index.ts'
GUIDE_DIR = ROOT / 'design-h5'

CSS_ORDER = [
    'tokens.css',
    'base.css',
    'shell.css',
    'layout.css',
    'data.css',
    'buttons.css',
    'forms.css',
    'navigation.css',
    'feedback.css',
    'pages.css',
    'responsive.css',
    'motion.css',
]


def extract_ui_components() -> list[str]:
    text = UI_INDEX.read_text(encoding='utf-8')
    names = re.findall(r'export\s*\{\s*default\s+as\s+(Wl[A-Za-z0-9]+)\s*\}', text)
    if not names:
        raise ValueError(f'No Wl* component exports found in {UI_INDEX}')
    return names


def bundle_css() -> tuple[str, dict[str, str]]:
    chunks = [
        '/* Auto-synced from web/src/design/*.css via design-h5/sync.py. Do not edit manually. */',
    ]
    for filename in CSS_ORDER:
        path = DESIGN_DIR / filename
        raw = path.read_text(encoding='utf-8')
        raw = raw.replace('url("/fonts/', 'url("../fonts/')
        chunks.append(f'\n/* === {filename} === */\n{raw.rstrip()}\n')

    combined = '\n'.join(chunks)
    if 'ChillRound' not in combined:
        raise ValueError('Expected ChillRound @font-face in web/src/design/tokens.css')

    tokens: dict[str, str] = {}
    for name, value in re.findall(r'(--wl-[\w-]+)\s*:\s*([^;}\n]+)', combined):
        tokens.setdefault(name, value.strip())
    return combined, tokens


def main() -> None:
    stamp = sys.argv[1] if len(sys.argv) > 1 else date.today().isoformat()
    components = extract_ui_components()
    css_bundle, tokens = bundle_css()

    styles_dir = GUIDE_DIR / 'styles'
    assets_dir = GUIDE_DIR / 'assets'
    styles_dir.mkdir(parents=True, exist_ok=True)
    assets_dir.mkdir(parents=True, exist_ok=True)

    (styles_dir / 'design-system.css').write_text(css_bundle, encoding='utf-8')

    brand_src = ROOT / 'web' / 'public' / 'brand-icon.png'
    if brand_src.is_file():
        shutil.copy2(brand_src, assets_dir / 'brand-icon.png')

    lucide_license = ROOT / 'web' / 'node_modules' / 'lucide-vue-next' / 'LICENSE'
    if lucide_license.is_file():
        shutil.copy2(lucide_license, GUIDE_DIR / 'lucide-LICENSE.txt')

    source_hashes = {
        str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()
        for path in sorted(DESIGN_DIR.glob('*'))
        if path.is_file()
    }

    existing_capture = {'light': [1309, 909], 'dark': [1309, 909], 'fixtureData': True}
    sync_path = ROOT / 'design-sync.json'
    if sync_path.is_file():
        try:
            prev = json.loads(sync_path.read_text(encoding='utf-8'))
            if isinstance(prev.get('capture'), dict):
                existing_capture = prev['capture']
        except Exception:
            pass

    record = {
        'source': [
            'web/src/design/tokens.css',
            'web/src/design/palettes.ts',
            'web/src/design/motion.css',
            'web/src/stores/theme.ts',
            'web/src/stores/motion.ts',
            'web/src/utils/motionEffects.ts',
            'web/src/components/ui/',
        ],
        'tool': 'HTML: design-h5/index.html (interactive standalone reference); actual Vue components: /reference',
        'naming': 'CSS custom property names and component export names unchanged',
        'synced': stamp,
        'tokens': tokens,
        'components': {name: 'drawn' for name in components},
        'capture': existing_capture,
        'sourceHashes': source_hashes,
    }
    sync_path.write_text(json.dumps(record, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(f'Synced {len(CSS_ORDER)} CSS modules, {len(tokens)} CSS tokens, and {len(components)} components.')


if __name__ == '__main__':
    main()

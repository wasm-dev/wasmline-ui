"""Export the actual /reference component DOM into the standalone guide.

Optional developer tool; Python is not required to build or run wasmline-ui.
Usage: python -I design-h5/sync.py LIGHT.json DARK.json PALETTES.js [YYYY-MM-DD]
"""
from pathlib import Path
import base64
from datetime import date
import hashlib
import html
import json
import re
import sys

root = Path(__file__).resolve().parent.parent
guide = root / 'design-h5'
light = json.loads(Path(sys.argv[1]).read_text())
dark = json.loads(Path(sys.argv[2]).read_text())
palette_js = Path(sys.argv[3]).read_text()
stamp = sys.argv[4] if len(sys.argv) > 4 else date.today().isoformat()
metadata = light['metadata']
entries = metadata['components']
expected = [entry['name'] for entry in entries]
if len(expected) != 26 or len(set(expected)) != 26:
    raise ValueError('Expected exactly 26 distinct component names')
for snapshot in (light, dark):
    if snapshot['count'] != 26 or {frame['name'] for frame in snapshot['frames']} != set(expected):
        raise ValueError('Snapshot is incomplete')
    if not snapshot.get('fontLoaded') or snapshot.get('overflow'):
        raise ValueError('Capture requires the font loaded and no page overflow')

assets = guide / 'snapshots'
assets.mkdir(exist_ok=True)
image_sources = {}
frames = {}
for mode, snapshot in [('light', light), ('dark', dark)]:
    for frame in snapshot['frames']:
        name = frame['name']
        if not re.fullmatch(r'Wl[A-Za-z0-9]+', name):
            raise ValueError('Unexpected component name')
        content = frame['html']
        images = list(re.finditer(r'src="data:image/png;base64,([A-Za-z0-9+/=]+)"', content))
        for index, match in reversed(list(enumerate(images))):
            data = base64.b64decode(match.group(1), validate=True)
            if not data.startswith(b'\x89PNG\r\n\x1a\n'):
                raise ValueError('Expected a PNG snapshot')
            relative = f'snapshots/{name}-{index}-{mode}.png'
            (guide / relative).write_bytes(data)
            image_sources[(name, index, mode)] = relative
            content = content[:match.start()] + f'src="{relative}" data-ref-image="{name}:{index}"' + content[match.end():]
        frames[(name, mode)] = content

# Canvas snapshots switch by tone; remaining markup reads the live CSS roles.
sections = []
for name in expected:
    content = frames[(name, 'light')]
    for index in range(20):
        first = image_sources.get((name, index, 'light'))
        second = image_sources.get((name, index, 'dark'))
        if first and second:
            content = content.replace(f'data-ref-image="{name}:{index}"', f'data-ref-image="{name}:{index}" data-ref-light="{first}" data-ref-dark="{second}"')
    content = content.replace('wl-reference-component', 'wl-reference-component wl-static-component')
    sections.append(content)

# Dialogs and toast are teleported outside their example sections. Include the
# actual rendered panels, not handmade look-alikes, when supplied by capture.
for component, filename, field in [('WlDialog', 'dialog-light.json', 'dialogHtml'), ('WlConfirmDialog', 'confirm-light.json', 'html'), ('WlConfirmDialog', 'confirm-busy-light.json', 'html'), ('WlToast', 'toast-light.json', 'html')]:
    source = Path(sys.argv[1]).parent / filename
    if source.exists():
        panel = json.loads(source.read_text()).get(field)
        if panel:
            index = expected.index(component)
            # A repeated teleported panel has a separate example ID namespace.
            suffix = filename.split('.')[0]
            panel = re.sub(r'(id|aria-labelledby)="([^"]+)"', lambda match: f'{match.group(1)}="{match.group(2)}-{suffix}"', panel)
            sections[index] = sections[index].rsplit('</section>', 1)[0] + f'<div class="wl-static-teleport"><p class="wl-section-sub">实际组件的只读状态快照 · {html.escape(suffix)}</p>{panel}</div></section>'

css = '\n'.join(path.read_text() for path in sorted((root / 'web/dist/assets').glob('*.css')))
css = css.replace('/fonts/', 'fonts/')
if not css or 'ChillRound' not in css:
    raise ValueError('Build web/dist before exporting')
tokens = {}
for name, value in re.findall(r'(--wl-[\w-]+)\s*:\s*([^;}]+)', css):
    tokens.setdefault(name, value.strip())
nav = ''.join(f'<a href="#{html.escape(entry["name"])}" title="{html.escape(entry["name"])}"><span class="wl-ref-number">{index + 1}</span><span class="wl-ref-name">{html.escape(entry["name"])}</span></a>' for index, entry in enumerate(entries))
options = ''.join(f'<option value="{html.escape(preset["id"])}">{html.escape(preset["zh"])} · {html.escape(preset["en"])}</option>' for preset in metadata['presets'])
rows = ''.join(f'<tr><td><code>{html.escape(name)}</code></td><td data-token-value="{html.escape(name)}">{html.escape(value)}</td></tr>' for name, value in tokens.items())

behavior = r'''
const root = document.documentElement;
const preset = document.getElementById('wl-ref-palette');
const tone = document.getElementById('wl-ref-tone');
let mode = 'light';
try { mode = localStorage.getItem('wl_reference_tone') || 'light'; preset.value = localStorage.getItem('wl_reference_palette') || 'monochrome'; } catch {}
function apply() {
  const custom = [...document.querySelectorAll('[data-custom-seed]')].map(input => parseInt(input.value.slice(1), 16));
  const id = document.getElementById('wl-ref-custom').checked ? 'custom' : preset.value;
  const scheme = schemeFor(id, mode === 'dark', custom);
  root.dataset.tone = mode; root.dataset.palette = id;
  for (const [name, value] of Object.entries(scheme)) if (CSS_VARS[name]) root.style.setProperty(CSS_VARS[name], value);
  tone.textContent = mode === 'dark' ? '切换日间' : '切换夜间';
  for (const image of document.querySelectorAll('[data-ref-image]')) image.src = mode === 'dark' ? image.dataset.refDark : image.dataset.refLight;
  for (const cell of document.querySelectorAll('[data-token-value]')) cell.textContent = getComputedStyle(root).getPropertyValue(cell.dataset.tokenValue).trim();
  try { localStorage.setItem('wl_reference_tone', mode); localStorage.setItem('wl_reference_palette', preset.value); } catch {}
}
preset.addEventListener('change', () => { document.getElementById('wl-ref-custom').checked = false; apply(); });
tone.addEventListener('click', () => { mode = mode === 'dark' ? 'light' : 'dark'; apply(); });
document.getElementById('wl-ref-collapse').addEventListener('click', () => {
  const compact = document.body.classList.toggle('is-ref-collapsed');
  document.getElementById('wl-ref-collapse').setAttribute('aria-expanded', String(!compact));
});
document.querySelectorAll('.wl-chart-data-toggle').forEach(btn => {
  btn.addEventListener('click', () => {
    const box = btn.closest('.wl-chart-data');
    if (!box) return;
    const next = !box.classList.contains('is-open');
    box.classList.toggle('is-open', next);
    btn.setAttribute('aria-expanded', String(next));
    const reveal = box.querySelector(':scope > .wl-reveal');
    if (reveal) {
      reveal.classList.toggle('is-open', next);
      if (next) reveal.removeAttribute('aria-hidden'); else reveal.setAttribute('aria-hidden', 'true');
      const inner = reveal.querySelector(':scope > .wl-reveal-inner');
      if (inner) inner.inert = !next;
    }
  });
});
document.querySelectorAll('[data-custom-seed], #wl-ref-custom').forEach(input => input.addEventListener('input', apply));
apply();
'''
layout = '''
.wl-ref-shell{max-width:1560px;margin:auto;padding:16px;display:grid;grid-template-columns:212px minmax(0,1fr);gap:24px;align-items:start}
.wl-ref-nav{position:sticky;top:16px;max-height:calc(100vh - 32px);overflow:auto;padding:12px;display:flex;flex-direction:column;gap:6px;border:1px solid var(--wl-outline-variant);border-radius:var(--wl-r-xl);background:var(--wl-card-bg)}
.wl-ref-nav a{padding:8px 10px;border-radius:var(--wl-r-sm);font-size:12px;background:var(--wl-surface-container-low)}
.wl-ref-content{display:flex;flex-direction:column;gap:24px;min-width:0}.wl-ref-number{display:none}.is-ref-collapsed .wl-ref-shell{grid-template-columns:56px minmax(0,1fr)}.is-ref-collapsed .wl-ref-name{display:none}.is-ref-collapsed .wl-ref-number{display:inline}
.wl-static-component{scroll-margin-top:20px}.wl-static-component button,.wl-static-component input,.wl-static-component [role=checkbox],.wl-static-component [role=switch],.wl-static-component [role=tab],.wl-static-component a{pointer-events:none}
.wl-static-component .wl-chart-data-toggle{pointer-events:auto;cursor:pointer}
#foundations.wl-chart-data{margin-top:0}#foundations>.wl-chart-data-toggle{font-size:var(--wl-text-section);color:var(--wl-on-surface)}
.wl-static-component input{cursor:default}.wl-static-component .wl-sidebar{position:relative;inset:auto;height:420px;z-index:1;transform:none}.wl-static-teleport{padding-top:16px;position:relative}.wl-static-teleport .wl-toast{position:relative;max-width:100%}
.wl-static-component .wl-chart{height:auto!important;overflow:auto}.wl-static-component .wl-dialog-panel{position:relative;margin-top:12px}.wl-ref-controls{display:flex;flex-wrap:wrap;gap:12px;align-items:center}.wl-ref-seeds{display:flex;flex-wrap:wrap;gap:12px}.wl-ref-seeds input[type=color]{width:56px;height:36px;border:1px solid var(--wl-outline-variant);border-radius:10px;background:var(--wl-surface)}.wl-ref-seeds input[type=checkbox]{width:20px;height:20px;accent-color:var(--wl-primary);vertical-align:middle}
@media(max-width:640px){.wl-ref-shell,.is-ref-collapsed .wl-ref-shell{padding:10px;grid-template-columns:48px minmax(0,1fr);gap:10px}.wl-ref-name{display:none}.wl-ref-number{display:inline}.wl-ref-nav{padding:4px;top:10px}.wl-ref-nav a{padding:8px 4px;text-align:center}.wl-ref-content{gap:16px}}
'''
chevron_svg = '<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" class="lucide lucide-chevron-right wl-icon" aria-hidden="true"><path d="m9 18 6-6-6-6"></path></svg>'
page = f'''<!doctype html>
<html lang="zh-CN" data-tone="light" data-palette="monochrome"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><title>wasmline UI Reference</title><style>{css}\n{layout}</style></head>
<body><div class="wl-ref-shell"><nav class="wl-ref-nav" aria-label="左侧组件索引"><button id="wl-ref-collapse" class="wl-btn wl-btn-outlined wl-btn-sm" type="button" aria-label="展开或收起组件索引" aria-expanded="true">索引</button><a href="#foundations" aria-label="设计基础"><span class="wl-ref-number">0</span><span class="wl-ref-name">设计基础</span></a>{nav}</nav><main class="wl-ref-content">
<header class="wl-card wl-card-spaced"><div class="wl-page-eyebrow">Design System · {stamp}</div><h1 class="wl-page-title">wasmline-ui 组件参考</h1><p class="wl-page-desc">全部 26 个真实共享组件的只读快照。固定数据不是业务结果；交互、焦点与动态状态请打开应用中的组件页。</p><div class="wl-ref-controls"><label class="wl-field-label" for="wl-ref-palette">预设配色</label><select id="wl-ref-palette" class="wl-select-trigger" style="width:auto;min-width:200px">{options}</select><button id="wl-ref-tone" class="wl-btn wl-btn-outlined" type="button">切换夜间</button><a class="wl-btn wl-btn-tonal" href="http://127.0.0.1:8787/reference" target="_blank" rel="noopener noreferrer">打开真实组件页</a></div><div class="wl-ref-seeds"><label><input id="wl-ref-custom" type="checkbox"> 自定义 RGB</label><input type="color" value="#006a6b" data-custom-seed aria-label="自定义主色"><input type="color" value="#4b6462" data-custom-seed aria-label="自定义辅助色"><input type="color" value="#795a30" data-custom-seed aria-label="自定义第三色"></div><p class="wl-section-sub">DOM 与样式来自构建后的应用。图表为青绿主题的明暗 PNG 快照，不在静态页重新计算。此页的设置不覆盖业务应用。</p></header>
<section id="foundations" class="wl-card wl-card-spaced wl-chart-data"><button type="button" class="wl-chart-data-toggle wl-section-title" aria-expanded="false" aria-controls="wl-foundations-body"><span class="wl-chart-data-chevron" aria-hidden="true">{chevron_svg}</span><span>设计基础 · {len(tokens)} 个 CSS 角色</span></button><div class="wl-reveal" aria-hidden="true"><div id="wl-foundations-body" class="wl-reveal-inner wl-chart-data-body" inert><p class="wl-section-sub">寒蝉半圆体；左侧导航；圆角 10 / 14 / 18 / 24 / 28 px；减少动画；图标来自 Lucide。表中为当前主题的实际 CSS 值。</p><div class="wl-table-wrap"><table class="wl-table" aria-label="设计 Tokens"><thead><tr><th>Token</th><th>当前值</th></tr></thead><tbody>{rows}</tbody></table></div></div></div></section>
{''.join(sections)}
<footer class="wl-card wl-card-spaced"><p>来源：web/src/design/、web/src/components/ui/ 与 /reference。同步记录：design-sync.json。</p><p class="wl-section-sub">字体和图标授权：<a href="fonts/ChillRound-OFL.txt">ChillRound OFL</a> · <a href="lucide-LICENSE.txt">Lucide ISC / Feather MIT</a>。生成后没有第三方网络依赖。</p></footer>
</main></div><script type="module">{palette_js}\n{behavior}</script></body></html>'''
(guide / 'index.html').write_text(page)
(guide / 'lucide-LICENSE.txt').write_text((root / 'web/node_modules/lucide-vue-next/LICENSE').read_text())
record = {
    'source': ['web/src/design/tokens.css', 'web/src/design/palettes.ts', 'web/src/components/ui/'],
    'tool': 'HTML: design-h5/index.html; actual Vue components: /reference',
    'naming': 'CSS custom property names and component export names unchanged',
    'synced': stamp,
    'tokens': tokens,
    'components': {name: 'drawn' for name in expected},
    'capture': {'light': light['viewport'], 'dark': dark['viewport'], 'fixtureData': True},
    'sourceHashes': {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest() for path in (root / 'web/src/design').glob('*') if path.is_file()},
}
(root / 'design-sync.json').write_text(json.dumps(record, ensure_ascii=False, indent=2) + '\n')
print(f'Exported {len(expected)} actual components, {len(tokens)} CSS roles and {len(image_sources)} PNG tone snapshots.')

export type CardStyleId =
  | 'default'
  | 'soft'
  | 'frosted'
  | 'liquid'
  | 'reflective'
  | 'blurred'
  | 'mica'
  | 'acrylic'
  | 'prism'
  | 'crystal'

export type OpticalCardStyleId = Exclude<CardStyleId, 'default'>

export interface CardStyleMeta {
  id: CardStyleId
  code: string
  zh: string
  en: string
  tagZh: string
  tagEn: string
  descZh: string
  descEn: string
  sampleTitleZh: string
  sampleTitleEn: string
  sampleSubZh: string
  sampleSubEn: string
  sampleValZh: string
  sampleValEn: string
  spec: string
}

export const DEFAULT_CARD_STYLE: CardStyleMeta = {
  id: 'default',
  code: '00 · Default',
  zh: '默认磨砂玻璃',
  en: 'Default Frosted',
  tagZh: 'blur 24px · 柔和通透磨砂',
  tagEn: 'blur 24px · refined shell frost',
  descZh: '导航栏、顶部栏与内容卡片统一采用柔和微光磨砂与细腻高光棱边，兼顾通透层次与长文可读性。',
  descEn: 'Refined frosted glass with soft top-lit gradient and crisp beveled rim across sidebar, topbar, and cards.',
  sampleTitleZh: 'wasmline-ui · 默认磨砂卡片',
  sampleTitleEn: 'wasmline-ui · Default Frosted Card',
  sampleSubZh: '4 层磨砂层次 · 细腻高光棱边',
  sampleSubEn: '4-layer frosted depth · beveled rim',
  sampleValZh: '默认',
  sampleValEn: 'Default',
  spec: 'blur(24px) · saturate(155%)',
}

export const OPTICAL_CARD_STYLES: readonly CardStyleMeta[] = [
  {
    id: 'soft',
    code: '01 · Soft Glow',
    zh: '柔光玻璃',
    en: 'Soft Glow',
    tagZh: 'blur 20px · 漫射柔光',
    tagEn: 'blur 20px · diffused glow',
    descZh: '柔和内外漫射光晕包裹卡片边缘，适合概览指标卡与轻度浮层面板。',
    descEn: 'Diffused inner and outer luminescence around edges, ideal for overview KPIs and soft panels.',
    sampleTitleZh: 'AOT 构建 · pulley64',
    sampleTitleEn: 'AOT Build · pulley64',
    sampleSubZh: '已完成编译 · 耗时 1.8s',
    sampleSubEn: 'Compiled · 1.8s elapsed',
    sampleValZh: '柔光',
    sampleValEn: 'Soft',
    spec: 'blur(20px) · saturate(145%)',
  },
  {
    id: 'frosted',
    code: '02 · Frosted',
    zh: '毛玻璃',
    en: 'Frosted',
    tagZh: 'blur 28px · 磨砂雾面',
    tagEn: 'blur 28px · matte frost',
    descZh: '均衡雾面磨砂削弱背景干扰，复杂内容与数据列表上文字对比度最稳定。',
    descEn: 'Balanced matte frost softens backdrop noise while preserving steady contrast for dense data.',
    sampleTitleZh: '产物仓库 · 24 份归档',
    sampleTitleEn: 'Artifact Store · 24 bundles',
    sampleSubZh: 'sha256 校验通过 · 18.4 MB',
    sampleSubEn: 'sha256 verified · 18.4 MB',
    sampleValZh: '磨砂',
    sampleValEn: 'Frosted',
    spec: 'blur(28px) · saturate(125%)',
  },
  {
    id: 'liquid',
    code: '03 · Liquid Glass',
    zh: '液态玻璃',
    en: 'Liquid Glass',
    tagZh: 'blur 10px · 折射高光',
    tagEn: 'blur 10px · refractive rim',
    descZh: '高通透低模糊搭配顶部镜面棱边与底部折射高光，立体通透、轻盈灵动。',
    descEn: 'High clarity and low blur with top specular rim and bottom refractive tint for crisp depth.',
    sampleTitleZh: 'Wasm 模块 · 184 KB',
    sampleTitleEn: 'Wasm Module · 184 KB',
    sampleSubZh: '14 个段 · 62 个导出函数',
    sampleSubEn: '14 sections · 62 exports',
    sampleValZh: '液态',
    sampleValEn: 'Liquid',
    spec: 'blur(10px) · saturate(195%)',
  },
  {
    id: 'reflective',
    code: '04 · Reflective',
    zh: '反射玻璃',
    en: 'Reflective',
    tagZh: 'blur 16px · 镜面反光',
    tagEn: 'blur 16px · specular sheen',
    descZh: '锐利斜向镀膜反光与清脆棱边高光，呈现精密工程仪表的科技质感。',
    descEn: 'Diagonal optical sheen and crisp edge highlight for a precision engineering surface.',
    sampleTitleZh: '兼容矩阵 · 12 项配置',
    sampleTitleEn: 'Compat Matrix · 12 profiles',
    sampleSubZh: 'x86_64 · aarch64 · pulley64',
    sampleSubEn: 'x86_64 · aarch64 · pulley64',
    sampleValZh: '反射',
    sampleValEn: 'Reflect',
    spec: 'blur(16px) · specular rim',
  },
  {
    id: 'blurred',
    code: '05 · Blurred',
    zh: '模糊玻璃',
    en: 'Blurred',
    tagZh: 'blur 44px · 深度高斯',
    tagEn: 'blur 44px · deep gaussian',
    descZh: '纯深度高斯虚化将背景融成克制色块，让视线专注前景信息与状态。',
    descEn: 'Deep Gaussian blur dissolves backdrop detail into calm color fields for focused reading.',
    sampleTitleZh: 'manifest.wlm · 已签名',
    sampleTitleEn: 'manifest.wlm · Signed',
    sampleSubZh: 'Ed25519 验签通过 · v1.1.6',
    sampleSubEn: 'Ed25519 verified · v1.1.6',
    sampleValZh: '纯模糊',
    sampleValEn: 'Blurred',
    spec: 'blur(44px) · saturate(110%)',
  },
  {
    id: 'mica',
    code: '06 · Mica',
    zh: '云母玻璃',
    en: 'Mica',
    tagZh: '低频环境色渗透',
    tagEn: 'ambient tint · high opacity',
    descZh: '高不透明度叠加微弱环境主题色渗透，视觉克制耐看，适合长表格与设置页。',
    descEn: 'High-opacity surface with subtle ambient theme bleed, comfortable for long reading sessions.',
    sampleTitleZh: '编译器缓存 · wasmtime',
    sampleTitleEn: 'Compiler Cache · wasmtime',
    sampleSubZh: '已就绪 · 离线模式可用',
    sampleSubEn: 'Ready · offline capable',
    sampleValZh: '云母',
    sampleValEn: 'Mica',
    spec: 'blur(60px) · high opacity',
  },
  {
    id: 'acrylic',
    code: '07 · Acrylic',
    zh: '亚克力玻璃',
    en: 'Acrylic',
    tagZh: '高饱和 + 提亮层',
    tagEn: 'high saturation · luminous',
    descZh: '高饱和透光叠加提亮层，兼具通透色彩与清晰层次，适合交互面板与卡片组。',
    descEn: 'Saturated translucency with a luminous veil, balancing vibrant depth and crisp hierarchy.',
    sampleTitleZh: '二进制对比 · -14.2 KB',
    sampleTitleEn: 'Binary Diff · -14.2 KB',
    sampleSubZh: '代码段缩减 7.4% · 无回归',
    sampleSubEn: 'Code section -7.4% · clean',
    sampleValZh: '亚克力',
    sampleValEn: 'Acrylic',
    spec: 'blur(30px) · saturate(185%)',
  },
  {
    id: 'prism',
    code: '08 · Prism',
    zh: '棱镜色散玻璃',
    en: 'Prism',
    tagZh: '虹彩色散 · 边缘折射',
    tagEn: 'iridescent · chromatic rim',
    descZh: '边缘呈现青蓝-紫-粉光学色散描边与轻度折射光晕，突出重点卡片与活跃状态。',
    descEn: 'Chromatic cyan-violet-rose edge refraction with subtle glow for expressive emphasis.',
    sampleTitleZh: '实时日志流 · SSE 就绪',
    sampleTitleEn: 'Live Log Stream · SSE Ready',
    sampleSubZh: '事件通道已连接 · 0 丢包',
    sampleSubEn: 'Channel active · 0 dropped',
    sampleValZh: '棱镜',
    sampleValEn: 'Prism',
    spec: 'blur(18px) · iridescent rim',
  },
  {
    id: 'crystal',
    code: '09 · Crystal',
    zh: '清透水晶玻璃',
    en: 'Crystal',
    tagZh: 'blur 12px · 切面棱边',
    tagEn: 'blur 12px · beveled clarity',
    descZh: '低雾高透水晶质感配双侧切面高光棱边，明暗双态皆通透利落，适合展示层次与数据卡片。',
    descEn: 'Low-haze crystal translucency with crisp beveled edges that stays clear and balanced in light and dark modes.',
    sampleTitleZh: '运行指标 · 正常',
    sampleTitleEn: 'Runtime Metrics · Healthy',
    sampleSubZh: 'RSS 42 MB · 并发任务 2',
    sampleSubEn: 'RSS 42 MB · 2 active jobs',
    sampleValZh: '水晶',
    sampleValEn: 'Crystal',
    spec: 'blur(12px) · crystal bevel',
  },
] as const

export const CARD_STYLES: readonly CardStyleMeta[] = [DEFAULT_CARD_STYLE, ...OPTICAL_CARD_STYLES]

export const CARD_STYLE_IDS: readonly CardStyleId[] = CARD_STYLES.map((item) => item.id)

export function isCardStyleId(value: unknown): value is CardStyleId {
  return typeof value === 'string' && CARD_STYLE_IDS.includes(value as CardStyleId)
}

export function cardStyleMeta(id: string): CardStyleMeta {
  return CARD_STYLES.find((item) => item.id === id) || DEFAULT_CARD_STYLE
}

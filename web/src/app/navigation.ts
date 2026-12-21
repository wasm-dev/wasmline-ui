import type { Component } from 'vue'
import type { SidebarGroup } from '../components/ui'
import { t } from '../i18n'

export type PageGroupId = 'build' | 'analyze' | 'system' | 'design'

interface Page {
  path: string
  name: string
  title: () => string
  groupId: PageGroupId
  icon: string
  component: () => Promise<{ default: Component }>
}

export const pages: Page[] = [
  { path: '/', name: 'dashboard', title: () => t('总览', 'Overview'), groupId: 'build', icon: 'overview', component: () => import('../views/DashboardView.vue') },
  { path: '/builds', name: 'builds', title: () => t('构建中心', 'Build Center'), groupId: 'build', icon: 'build', component: () => import('../views/BuildsView.vue') },
  { path: '/artifacts', name: 'artifacts', title: () => t('产物仓库', 'Artifact Store'), groupId: 'build', icon: 'package', component: () => import('../views/ArtifactsView.vue') },
  { path: '/matrix', name: 'matrix', title: () => t('兼容矩阵', 'Compatibility Matrix'), groupId: 'analyze', icon: 'matrix', component: () => import('../views/MatrixView.vue') },
  { path: '/wlm', name: 'wlm', title: () => t('wlm 检查器', 'wlm Inspector'), groupId: 'analyze', icon: 'manifest', component: () => import('../views/WlmView.vue') },
  { path: '/wasm', name: 'wasm', title: () => t('Wasm 分析', 'Wasm Analysis'), groupId: 'analyze', icon: 'wasm', component: () => import('../views/WasmView.vue') },
  { path: '/compilers', name: 'compilers', title: () => t('编译器管理', 'Compiler Assets'), groupId: 'analyze', icon: 'terminal', component: () => import('../views/CompilersView.vue') },
  { path: '/github', name: 'github', title: () => t('GitHub 解析', 'GitHub Resolver'), groupId: 'analyze', icon: 'github', component: () => import('../views/GitHubView.vue') },
  { path: '/settings', name: 'settings', title: () => t('设置', 'Settings'), groupId: 'system', icon: 'settings', component: () => import('../views/SettingsView.vue') },
]

export const groupLabels: Record<PageGroupId, () => string> = {
  build: () => t('构建', 'Build'),
  analyze: () => t('分析', 'Analyze'),
  system: () => t('系统', 'System'),
  design: () => t('设计', 'Design'),
}

export function navigationGroups(): SidebarGroup[] {
  return (['build', 'analyze', 'system'] as const).map((id) => ({
    id,
    label: groupLabels[id](),
    items: pages.filter((page) => page.groupId === id).map((page) => ({ to: page.path, label: page.title(), icon: page.icon })),
  }))
}

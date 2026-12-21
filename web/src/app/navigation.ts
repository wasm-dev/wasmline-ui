import type { Component } from 'vue'
import type { SidebarGroup } from '../components/ui'

interface Page {
  path: string
  name: string
  title: string
  group: string
  icon: string
  component: () => Promise<{ default: Component }>
}

export const pages: Page[] = [
  { path: '/', name: 'dashboard', title: '总览', group: '构建', icon: 'overview', component: () => import('../views/DashboardView.vue') },
  { path: '/builds', name: 'builds', title: '构建中心', group: '构建', icon: 'build', component: () => import('../views/BuildsView.vue') },
  { path: '/artifacts', name: 'artifacts', title: '产物仓库', group: '构建', icon: 'package', component: () => import('../views/ArtifactsView.vue') },
  { path: '/matrix', name: 'matrix', title: '兼容矩阵', group: '分析', icon: 'matrix', component: () => import('../views/MatrixView.vue') },
  { path: '/wlm', name: 'wlm', title: 'wlm 检查器', group: '分析', icon: 'manifest', component: () => import('../views/WlmView.vue') },
  { path: '/wasm', name: 'wasm', title: 'Wasm 分析', group: '分析', icon: 'wasm', component: () => import('../views/WasmView.vue') },
  { path: '/compilers', name: 'compilers', title: '编译器管理', group: '分析', icon: 'terminal', component: () => import('../views/CompilersView.vue') },
  { path: '/github', name: 'github', title: 'GitHub 解析', group: '分析', icon: 'github', component: () => import('../views/GitHubView.vue') },
  { path: '/settings', name: 'settings', title: '设置', group: '系统', icon: 'settings', component: () => import('../views/SettingsView.vue') },
]

export const navigationGroups: SidebarGroup[] = ['构建', '分析', '系统'].map((label, index) => ({
  id: ['build', 'analyze', 'system'][index], label,
  items: pages.filter((page) => page.group === label).map((page) => ({ to: page.path, label: page.title, icon: page.icon })),
}))

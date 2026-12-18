import { createRouter, createWebHistory } from 'vue-router'
import DashboardView from '../views/DashboardView.vue'
import BuildsView from '../views/BuildsView.vue'
import BuildDetailView from '../views/BuildDetailView.vue'
import ArtifactsView from '../views/ArtifactsView.vue'
import MatrixView from '../views/MatrixView.vue'
import WlmView from '../views/WlmView.vue'
import WasmView from '../views/WasmView.vue'
import CompilersView from '../views/CompilersView.vue'
import GitHubView from '../views/GitHubView.vue'
import SettingsView from '../views/SettingsView.vue'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'dashboard', component: DashboardView, meta: { title: '总览' } },
    { path: '/builds', name: 'builds', component: BuildsView, meta: { title: '构建中心' } },
    { path: '/builds/:id', name: 'build-detail', component: BuildDetailView, meta: { title: '构建详情' } },
    { path: '/artifacts', name: 'artifacts', component: ArtifactsView, meta: { title: '产物仓库' } },
    { path: '/matrix', name: 'matrix', component: MatrixView, meta: { title: '兼容矩阵' } },
    { path: '/wlm', name: 'wlm', component: WlmView, meta: { title: 'wlm 检查器' } },
    { path: '/wasm', name: 'wasm', component: WasmView, meta: { title: 'Wasm 分析' } },
    { path: '/compilers', name: 'compilers', component: CompilersView, meta: { title: '编译器管理' } },
    { path: '/github', name: 'github', component: GitHubView, meta: { title: 'GitHub 解析' } },
    { path: '/settings', name: 'settings', component: SettingsView, meta: { title: '设置' } },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
})

router.afterEach((to) => {
  const title = typeof to.meta.title === 'string' ? to.meta.title : ''
  document.title = title ? `${title} · wasmline-ui` : 'wasmline-ui'
})

export default router

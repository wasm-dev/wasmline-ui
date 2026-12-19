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
  scrollBehavior(_to, _from, savedPosition) {
    if (savedPosition) return savedPosition
    return { top: 0, behavior: 'auto' }
  },
  routes: [
    { path: '/', name: 'dashboard', component: DashboardView, meta: { title: '总览', group: '构建' } },
    { path: '/builds', name: 'builds', component: BuildsView, meta: { title: '构建中心', group: '构建' } },
    {
      path: '/builds/:id',
      name: 'build-detail',
      component: BuildDetailView,
      meta: { title: '构建详情', group: '构建', parentTitle: '构建中心', parentPath: '/builds', activeNav: '/builds' },
    },
    { path: '/artifacts', name: 'artifacts', component: ArtifactsView, meta: { title: '产物仓库', group: '构建' } },
    { path: '/matrix', name: 'matrix', component: MatrixView, meta: { title: '兼容矩阵', group: '分析' } },
    { path: '/wlm', name: 'wlm', component: WlmView, meta: { title: 'wlm 检查器', group: '分析' } },
    { path: '/wasm', name: 'wasm', component: WasmView, meta: { title: 'Wasm 分析', group: '分析' } },
    { path: '/compilers', name: 'compilers', component: CompilersView, meta: { title: '编译器管理', group: '分析' } },
    { path: '/github', name: 'github', component: GitHubView, meta: { title: 'GitHub 解析', group: '分析' } },
    { path: '/settings', name: 'settings', component: SettingsView, meta: { title: '设置', group: '系统' } },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
})

router.afterEach((to) => {
  const title = typeof to.meta.title === 'string' ? to.meta.title : ''
  document.title = title ? `${title} · wasmline-ui` : 'wasmline-ui'
})

export default router

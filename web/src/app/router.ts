import { createRouter, createWebHistory, type RouteRecordRaw } from 'vue-router'
import { pages } from './navigation'

const routes: RouteRecordRaw[] = pages.map((page) => ({
  path: page.path, name: page.name, component: page.component,
  meta: { title: page.title, group: page.group },
}))
routes.push(
  {
    path: '/builds/:id', name: 'build-detail', component: () => import('../views/BuildDetailView.vue'),
    meta: { title: '构建详情', group: '构建', parentTitle: '构建中心', parentPath: '/builds', activeNav: '/builds' },
  },
  {
    path: '/reference', name: 'reference', component: () => import('../views/ReferenceView.vue'),
    meta: { title: '组件参考', group: '设计' },
  },
  { path: '/:pathMatch(.*)*', redirect: '/' },
)

const router = createRouter({
  history: createWebHistory(), routes,
  scrollBehavior(_to, _from, savedPosition) { return savedPosition || { top: 0, behavior: 'auto' } },
})
router.afterEach((to) => {
  const title = typeof to.meta.title === 'string' ? to.meta.title : ''
  document.title = title ? `${title} · wasmline-ui` : 'wasmline-ui'
})
export default router

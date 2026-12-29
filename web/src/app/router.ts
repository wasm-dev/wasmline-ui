import { createRouter, createWebHistory, type RouteRecordRaw } from 'vue-router'
import { pages } from './navigation'
import { t } from '../i18n'

const routes: RouteRecordRaw[] = pages.map((page) => ({
  path: page.path, name: page.name, component: page.component,
  meta: { title: page.title, groupId: page.groupId, icon: page.icon },
}))
routes.push(
  {
    path: '/builds/:id', name: 'build-detail', component: () => import('../views/BuildDetailView.vue'),
    meta: { title: () => t('构建详情', 'Build Details'), groupId: 'build', icon: 'build', parentTitle: () => t('构建中心', 'Build Center'), parentPath: '/builds', activeNav: '/builds' },
  },
  {
    path: '/reference', name: 'reference', component: () => import('../views/ReferenceView.vue'),
    meta: { title: () => t('组件参考', 'Component Reference'), groupId: 'design', icon: 'sparkles' },
  },
  { path: '/:pathMatch(.*)*', redirect: '/' },
)

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL), routes,
  scrollBehavior(to, from, savedPosition) {
    if (savedPosition) return savedPosition
    if (to.path === from.path) return false
    return { top: 0, behavior: 'auto' }
  },
})
export default router

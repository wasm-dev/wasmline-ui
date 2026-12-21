import { computed, nextTick, onMounted, ref, watch, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import { api } from '../../api/services'
import type { SignManifestRequest } from '../../api/types'
import { useAsyncTask } from '../../composables/useAsyncTask'
import { useBuildLogs } from '../../composables/useBuildLogs'
import { usePolling } from '../../composables/usePolling'
import { useConfirm } from '../../stores/confirm'
import { useToastStore } from '../../stores/toast'
import { artifactFilename, isActiveBuild } from '../../utils/build'
import { triggerDownload } from '../../utils/format'
import { t } from '../../i18n'

function emptySignForm() {
  return { pluginId: '', version: '1.0.0', versionCode: 1, displayName: '', author: '', description: '', iconUrl: '', homePageUrl: '', publicKeyId: '' }
}
export function useBuildDetails(jobId: Ref<string>) {
  const router = useRouter()
  const toast = useToastStore()
  const { confirm } = useConfirm()
  const resource = useAsyncTask((signal, id: string) => api.builds.get(id, signal))
  const cancelTask = useAsyncTask((signal, id: string) => api.builds.cancel(id, signal))
  const retryTask = useAsyncTask((signal, id: string) => api.builds.retry(id, signal))
  const downloadTask = useAsyncTask((signal, sha: string) => api.artifacts.download(sha, signal))
  const signTask = useAsyncTask((signal, request: SignManifestRequest) => api.manifests.sign(request, signal))
  const packageTask = useAsyncTask((signal, sha: string) => api.manifests.download(sha, signal))
  const service = useAsyncTask((signal) => api.status(signal))
  const job = resource.data
  const active = computed(() => isActiveBuild(job.value?.status))
  const logs = useBuildLogs(jobId, active, computed(() => job.value?.logs || ''))
  const signForm = ref(emptySignForm())
  const validationError = ref('')
  const autoScroll = ref(true)
  const logPanel = ref<HTMLElement | null>(null)
  const record = computed(() => job.value?.record || null)
  const busy = computed(() => cancelTask.pending.value || retryTask.pending.value)
  const error = computed(() => [resource.error.value, cancelTask.error.value, retryTask.error.value, downloadTask.error.value, validationError.value, signTask.error.value, packageTask.error.value].filter(Boolean).join('\n'))
  watch(jobId, async (id) => {
    resource.reset(); signTask.reset(); validationError.value = ''; signForm.value = emptySignForm()
    const result = await resource.run(id)
    if (result.ok && !signForm.value.pluginId) signForm.value.pluginId = result.value.inputName.replace(/\.wasm$/i, '')
  }, { immediate: true })
  watch(logs.text, async () => {
    if (!autoScroll.value) return
    await nextTick()
    if (logPanel.value) logPanel.value.scrollTop = logPanel.value.scrollHeight
  })
  usePolling(() => resource.run(jobId.value), 2000, () => active.value && !resource.pending.value)
  onMounted(() => { void service.run() })
  async function loadJob() { const result = await resource.run(jobId.value); if (result.ok) logs.reload() }
  async function cancel() {
    if (busy.value || !active.value) return
    await confirm({
      title: t('取消构建任务', 'Cancel build job'), message: t('请求服务端取消当前任务。已经完成的编译步骤与日志会保留，正在执行的子进程可能需要等待结束。', 'Ask the server to cancel this job. Completed build steps and logs are kept; a running subprocess may take a moment to stop.'),
      detail: job.value?.inputName, confirmText: t('取消构建', 'Cancel build'), cancelText: t('继续构建', 'Keep building'), variant: 'danger',
      onConfirm: async () => {
        const result = await cancelTask.run(jobId.value)
        if (!result.ok) throw new Error(cancelTask.error.value || t('取消请求未完成', 'Cancel request did not complete'))
        toast.show(t('已请求取消构建', 'Build cancellation requested')); await loadJob()
      },
    })
  }
  async function retry() {
    if (busy.value) return
    const result = await retryTask.run(jobId.value)
    if (result.ok) { toast.show(t('已创建重试任务', 'Retry job created')); await router.push(`/builds/${result.value.id}`) }
  }
  async function signManifest() {
    if (signTask.pending.value) return
    validationError.value = ''
    if (!signForm.value.pluginId.trim() || !signForm.value.version.trim()) { validationError.value = t('pluginId 与 version 不能为空', 'pluginId and version are required'); return }
    const form = signForm.value
    if (!Number.isSafeInteger(form.versionCode) || form.versionCode < 0) { validationError.value = t('versionCode 必须是 JavaScript 可精确表示的非负整数', 'versionCode must be a non-negative integer within JavaScript safe integer range'); return }
    signTask.reset()
    const result = await signTask.run({
      buildId: jobId.value, pluginId: form.pluginId.trim(), version: form.version.trim(), versionCode: form.versionCode,
      displayName: form.displayName || undefined, author: form.author || undefined, description: form.description || undefined,
      iconUrl: form.iconUrl || undefined, homePageUrl: form.homePageUrl || undefined, publicKeyId: form.publicKeyId || undefined,
    })
    if (result.ok) toast.show(t('manifest.wlm 已签名并保存', 'manifest.wlm signed and saved'))
  }
  return { job, record, busy, active, error, logs, autoScroll, logPanel, signForm, loadJob, cancel, retry, signManifest,
    loading: resource.pending, signing: signTask.pending, signResult: signTask.data, signingConfigured: computed(() => service.data.value?.signingConfigured),
    downloadOutput: async (sha: string, format: string) => {
      if (downloadTask.pending.value) return
      const result = await downloadTask.run(sha)
      if (result.ok) triggerDownload(result.value, artifactFilename(sha, format))
    },
    downloadPackage: async () => {
      if (!signTask.data.value || packageTask.pending.value) return
      const result = await packageTask.run(signTask.data.value.sha256)
      if (result.ok) triggerDownload(result.value, 'manifest.wlm')
    },
  }
}

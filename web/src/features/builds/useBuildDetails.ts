import { computed, nextTick, onMounted, ref, watch, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import { api } from '../../api/services'
import type { SignManifestRequest } from '../../api/types'
import { useAsyncTask } from '../../composables/useAsyncTask'
import { useBuildLogs } from '../../composables/useBuildLogs'
import { usePolling } from '../../composables/usePolling'
import { useConfirm } from '../../stores/confirm'
import { useDownloadsStore } from '../../stores/downloads'
import { useHandoffStore } from '../../stores/handoff'
import { useToastStore } from '../../stores/toast'
import { artifactFilename, isActiveBuild } from '../../utils/build'
import { shortHash, triggerDownload } from '../../utils/format'
import { t } from '../../i18n'

function emptySignForm() {
  return { pluginId: '', version: '1.0.0', versionCode: 1, displayName: '', author: '', description: '', iconUrl: '', homePageUrl: '', publicKeyId: '' }
}

export function useBuildDetails(jobId: Ref<string>) {
  const router = useRouter()
  const toast = useToastStore()
  const downloads = useDownloadsStore()
  const handoff = useHandoffStore()
  const { confirm } = useConfirm()
  const resource = useAsyncTask((signal, id: string) => api.builds.get(id, signal))
  const cancelTask = useAsyncTask((signal, id: string) => api.builds.cancel(id, signal))
  const retryTask = useAsyncTask((signal, id: string) => api.builds.retry(id, signal))
  const deleteTask = useAsyncTask((signal, id: string) => api.builds.remove(id, signal))
  const downloadTask = useAsyncTask((signal, sha: string) => api.artifacts.download(sha, signal))
  const bundleTask = useAsyncTask((signal, id: string, layout: 'standard' | 'readable' = 'standard') =>
    api.builds.bundle(id, layout, signal),
  )
  const previewTask = useAsyncTask((signal, request: SignManifestRequest) => api.manifests.preview(request, signal))
  const signTask = useAsyncTask((signal, request: SignManifestRequest) => api.manifests.sign(request, signal))
  const packageTask = useAsyncTask((signal, sha: string) => api.manifests.download(sha, signal))
  const signedBundleTask = useAsyncTask((signal, sha: string) => api.manifests.bundle(sha, signal))
  const service = useAsyncTask((signal) => api.status(signal))
  const job = resource.data
  const active = computed(() => isActiveBuild(job.value?.status))
  const logs = useBuildLogs(jobId, active, computed(() => job.value?.logs || ''))
  const signForm = ref(emptySignForm())
  const validationError = ref('')
  const autoScroll = ref(true)
  const logPanel = ref<HTMLElement | null>(null)
  const record = computed(() => job.value?.record || null)
  const busy = computed(() => cancelTask.pending.value || retryTask.pending.value || deleteTask.pending.value)
  const error = computed(() => [
    resource.error.value, cancelTask.error.value, retryTask.error.value, deleteTask.error.value,
    downloadTask.error.value, bundleTask.error.value, validationError.value,
    previewTask.error.value, signTask.error.value, packageTask.error.value, signedBundleTask.error.value,
  ].filter(Boolean).join('\n'))

  watch(jobId, async (id) => {
    resource.reset(); signTask.reset(); previewTask.reset(); validationError.value = ''; signForm.value = emptySignForm()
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

  function buildSignPayload(): SignManifestRequest | null {
    validationError.value = ''
    if (!signForm.value.pluginId.trim() || !signForm.value.version.trim()) {
      validationError.value = t('pluginId 与 version 不能为空', 'pluginId and version are required')
      return null
    }
    const form = signForm.value
    if (!Number.isSafeInteger(form.versionCode) || form.versionCode < 0) {
      validationError.value = t('versionCode 必须是 JavaScript 可精确表示的非负整数', 'versionCode must be a non-negative integer within JavaScript safe integer range')
      return null
    }
    return {
      buildId: jobId.value, pluginId: form.pluginId.trim(), version: form.version.trim(), versionCode: form.versionCode,
      displayName: form.displayName || undefined, author: form.author || undefined, description: form.description || undefined,
      iconUrl: form.iconUrl || undefined, homePageUrl: form.homePageUrl || undefined, publicKeyId: form.publicKeyId || undefined,
    }
  }

  async function loadJob() { const result = await resource.run(jobId.value); if (result.ok) logs.reload() }
  async function cancel() {
    if (busy.value || !active.value) return
    await confirm({
      title: t('取消构建任务', 'Cancel build job'), message: t('请求服务端取消当前任务并终止编译子进程。已完成的步骤与日志会保留。', 'Cancel this job and terminate active compiler subprocesses. Completed steps and logs are kept.'),
      detail: job.value?.inputName, confirmText: t('取消构建', 'Cancel build'), cancelText: t('继续构建', 'Keep building'), variant: 'danger',
      onConfirm: async () => {
        const result = await cancelTask.run(jobId.value)
        if (!result.ok) throw new Error(cancelTask.error.value || t('取消请求未完成', 'Cancel request did not complete'))
        toast.show(t('已请求取消构建', 'Build cancellation requested'), { variant: 'warning' })
        await loadJob()
      },
    })
  }
  async function retry() {
    if (busy.value) return
    const result = await retryTask.run(jobId.value)
    if (result.ok) {
      toast.show(t('已创建重试任务', 'Retry job created'), { variant: 'success' })
      await router.push(`/builds/${result.value.id}`)
    }
  }
  async function removeJob() {
    if (busy.value || active.value) return
    await confirm({
      title: t('删除构建任务', 'Delete build job'),
      message: t('将删除该任务记录、日志及输入文件副本；内容寻址产物仓库中的共享产物保持不变。', 'Deletes this job record, logs, and staged input copy; shared artifacts in the content store remain untouched.'),
      detail: `${job.value?.inputName || ''} · ${jobId.value}`,
      confirmText: t('确认删除', 'Delete'),
      cancelText: t('取消', 'Cancel'),
      variant: 'danger',
      onConfirm: async () => {
        const result = await deleteTask.run(jobId.value)
        if (!result.ok) throw new Error(deleteTask.error.value || t('删除失败', 'Delete failed'))
        toast.show(t('构建任务已删除', 'Build job deleted'), { variant: 'success' })
        await router.push('/builds?tab=history')
      },
    })
  }
  function cloneConfig() {
    if (!job.value?.request) return
    handoff.buildConfig = { ...job.value.request }
    toast.show(t('已载入构建配置到新建构建表单', 'Build configuration copied to New Build form'), { variant: 'info' })
    void router.push('/builds')
  }
  async function previewManifest() {
    if (previewTask.pending.value) return
    const payload = buildSignPayload()
    if (!payload) return
    await previewTask.run(payload)
  }
  async function signManifest() {
    if (signTask.pending.value) return
    const payload = buildSignPayload()
    if (!payload) return
    signTask.reset()
    const result = await signTask.run(payload)
    if (result.ok) toast.show(t('manifest.wlm 已签名并保存', 'manifest.wlm signed and saved'), { variant: 'success' })
  }
  function inspectSignedManifest() {
    const signed = signTask.data.value
    if (!signed?.report) return
    handoff.wlmReport = { report: signed.report, label: `${signed.pluginId} @ ${signed.version}` }
    void router.push('/wlm')
  }

  return {
    job, record, busy, active, error, logs, autoScroll, logPanel, signForm,
    loadJob, cancel, retry, removeJob, cloneConfig, previewManifest, signManifest, inspectSignedManifest,
    loading: resource.pending,
    signing: signTask.pending,
    previewing: previewTask.pending,
    previewResult: previewTask.data,
    signResult: signTask.data,
    bundling: bundleTask.pending,
    bundlingSigned: signedBundleTask.pending,
    signingConfigured: computed(() => service.data.value?.signingConfigured),
    downloadOutput: async (sha: string, format: string) => {
      if (downloadTask.pending.value) return
      const filename = artifactFilename(sha, format)
      const dlId = downloads.begin({ kind: 'artifact', name: filename, detail: format })
      const result = await downloadTask.run(sha)
      if (result.ok) {
        downloads.finish(dlId, { sizeBytes: result.value.size })
        triggerDownload(result.value, filename)
        toast.show(t('已开始下载产物', 'Started downloading artifact'), { variant: 'success' })
      } else {
        downloads.fail(dlId, downloadTask.error.value || undefined)
      }
    },
    downloadPackage: async () => {
      if (!signTask.data.value || packageTask.pending.value) return
      const sha = signTask.data.value.sha256
      const filename = `manifest-${shortHash(sha, 8).replace('…', '')}.wlm`
      const dlId = downloads.begin({ kind: 'manifest', name: filename, detail: 'manifest.wlm' })
      const result = await packageTask.run(sha)
      if (result.ok) {
        downloads.finish(dlId, { sizeBytes: result.value.size })
        triggerDownload(result.value, 'manifest.wlm')
        toast.show(t('已开始下载 manifest.wlm', 'Started downloading manifest.wlm'), { variant: 'success' })
      } else {
        downloads.fail(dlId, packageTask.error.value || undefined)
      }
    },
    downloadSignedBundle: async () => {
      const signed = signTask.data.value
      if (!signed || signedBundleTask.pending.value) return
      const plugin = (signed.pluginId || signForm.value.pluginId || 'wasmline-plugin').trim()
      const version = (signed.version || signForm.value.version || 'bundle').trim()
      const filename = `${plugin}-${version}.zip`
      const dlId = downloads.begin({ kind: 'manifest', name: filename, detail: 'Signed Release Bundle (.zip)' })
      const result = await signedBundleTask.run(signed.sha256)
      if (result.ok) {
        downloads.finish(dlId, { sizeBytes: result.value.size })
        triggerDownload(result.value, filename)
        toast.show(t('已开始下载完整发布包 (.zip)', 'Started downloading full Release Bundle (.zip)'), { variant: 'success' })
      } else {
        downloads.fail(dlId, signedBundleTask.error.value || undefined)
      }
    },
    downloadBundle: async (layout: 'standard' | 'readable' = 'standard') => {
      if (bundleTask.pending.value) return
      const suffix = layout === 'readable' ? '-readable' : ''
      const filename = `wasmline-build-${jobId.value.slice(0, 12)}${suffix}.zip`
      const detail = layout === 'readable'
        ? t('构建产物包 · 平台命名 (.zip)', 'Build Artifacts · Readable (.zip)')
        : t('构建产物包 · 标准 CAS (.zip)', 'Build Artifacts · CAS (.zip)')
      const dlId = downloads.begin({ kind: 'artifact', name: filename, detail })
      const result = await bundleTask.run(jobId.value, layout)
      if (result.ok) {
        downloads.finish(dlId, { sizeBytes: result.value.size })
        triggerDownload(result.value, filename)
        toast.show(
          layout === 'readable'
            ? t('已开始下载平台命名产物包 (.zip)', 'Started downloading readable artifacts bundle (.zip)')
            : t('已开始下载构建产物包 (.zip)（不含 manifest.wlm）', 'Started downloading build artifacts bundle (.zip, without manifest.wlm)'),
          { variant: 'success' },
        )
      } else {
        downloads.fail(dlId, bundleTask.error.value || undefined)
      }
    },
  }
}

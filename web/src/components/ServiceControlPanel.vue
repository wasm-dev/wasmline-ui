<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlErrorState, WlIcon, WlInput, WlKpiCard, WlNumberInput, WlSkeleton, WlSwitch, WlTextTransition } from './ui'
import { api } from '../api/services'
import type { DaemonAction, ServiceOverview } from '../api/types'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useClipboard } from '../composables/useClipboard'
import { useConfirmStore } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { t } from '../i18n'

const emit = defineEmits<{ (event: 'updated'): void }>()

const confirm = useConfirmStore()
const toast = useToastStore()
const copy = useClipboard()

const serviceTask = useAsyncTask((signal) => api.service.get(signal))
const configTask = useAsyncTask((signal, host: string, port: number, restart: boolean) =>
  api.service.updateConfig({ host, port, restart }, signal),
)
const restartTask = useAsyncTask((signal) => api.service.restart(signal))
const daemonTask = useAsyncTask((signal, action: DaemonAction, host?: string, port?: number) =>
  api.service.daemon({ action, host, port }, signal),
)

const service = computed<ServiceOverview | null>(() => serviceTask.data.value)
const hostInput = ref('127.0.0.1')
const portInput = ref(3475)
const restarting = ref(false)
const restartMessage = ref('')
let alive = true

const quickPorts = [3475, 8787, 8080, 9000]

const isLanMode = computed(() => {
  const value = hostInput.value.trim()
  return value === '0.0.0.0' || value === '::'
})

const isLocalMode = computed(() => {
  const value = hostInput.value.trim().toLowerCase()
  return value === '127.0.0.1' || value === 'localhost' || value === '::1'
})

const configDirty = computed(() => {
  if (!service.value) return false
  return hostInput.value.trim() !== service.value.configuredHost || portInput.value !== service.value.configuredPort
})

const busy = computed(() =>
  configTask.pending.value || restartTask.pending.value || daemonTask.pending.value || restarting.value,
)

const error = computed(() =>
  [serviceTask.error.value, configTask.error.value, restartTask.error.value, daemonTask.error.value]
    .filter(Boolean)
    .join('\n'),
)

const daemonStatusBadge = computed<{ label: string; variant: 'success' | 'warning' | 'neutral' }>(() => {
  const daemon = service.value?.daemon
  if (!daemon || !daemon.supported) return { label: t('当前系统不支持', 'Unsupported'), variant: 'neutral' }
  if (daemon.active) return { label: t('运行中', 'Active'), variant: 'success' }
  if (daemon.installed) return { label: t('已安装 · 未启动', 'Installed · Stopped'), variant: 'warning' }
  return { label: t('未安装', 'Not installed'), variant: 'neutral' }
})

function formatUptime(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds))
  const d = Math.floor(s / 86400)
  const h = Math.floor((s % 86400) / 3600)
  const m = Math.floor((s % 3600) / 60)
  const rem = s % 60
  if (d > 0) return `${d}d ${h}h ${m}m`
  if (h > 0) return `${h}h ${m}m`
  if (m > 0) return `${m}m ${rem}s`
  return `${rem}s`
}

function syncFormFromOverview(data: ServiceOverview) {
  hostInput.value = data.configuredHost
  portInput.value = data.configuredPort
}

async function load() {
  const res = await serviceTask.run()
  if (res.ok) {
    syncFormFromOverview(res.value)
  }
}

function setListenMode(mode: 'local' | 'lan') {
  hostInput.value = mode === 'lan' ? '0.0.0.0' : '127.0.0.1'
}

function buildTargetBrowserUrl(targetHost: string, targetPort: number): string {
  if (typeof window === 'undefined') return `http://127.0.0.1:${targetPort}/`
  const currentHost = window.location.hostname || '127.0.0.1'
  const protocol = window.location.protocol || 'http:'
  let nextHostname = currentHost
  if (targetHost === '127.0.0.1' || targetHost === '::1') {
    nextHostname = targetHost === '::1' ? '[::1]' : '127.0.0.1'
  } else if (targetHost !== '0.0.0.0' && targetHost !== '::') {
    nextHostname = targetHost.includes(':') && !targetHost.startsWith('[') ? `[${targetHost}]` : targetHost
  }
  return `${protocol}//${nextHostname}:${targetPort}${window.location.pathname}${window.location.search}${window.location.hash}`
}

async function waitForReconnect(options: {
  previousPid?: number
  previousStartedAt?: string
  targetHost: string
  targetPort: number
  sameOrigin: boolean
}) {
  restarting.value = true
  restartMessage.value = options.sameOrigin
    ? t('服务端正在优雅重启，等待新实例就绪…', 'Server is restarting gracefully; waiting for new instance…')
    : t(`正在切换到端口 ${options.targetPort}，等待新地址就绪后自动跳转…`, `Switching to port ${options.targetPort}; waiting for new address…`)

  const targetUrl = buildTargetBrowserUrl(options.targetHost, options.targetPort)
  const targetOrigin = new URL(targetUrl).origin
  const deadline = Date.now() + 35_000
  let sawDowntime = false

  // Give the old process a brief moment to initiate shutdown.
  await new Promise((resolve) => window.setTimeout(resolve, 650))

  while (alive && Date.now() < deadline) {
    try {
      if (options.sameOrigin) {
        const health = await api.health()
        const pidChanged = options.previousPid !== undefined && health.pid !== undefined && health.pid !== options.previousPid
        const startedChanged = Boolean(options.previousStartedAt && health.startedAt && health.startedAt !== options.previousStartedAt)
        if (pidChanged || startedChanged || sawDowntime) {
          restarting.value = false
          restartMessage.value = ''
          toast.show(t('服务端已重启完成，正在刷新状态…', 'Server restarted; refreshing…'))
          await load()
          emit('updated')
          return
        }
      } else {
        // Cross-port probe: fetch with no-cors resolves once the new listener accepts HTTP.
        await fetch(`${targetOrigin}/api/health`, { mode: 'no-cors', cache: 'no-store' })
        toast.show(t(`新端口已就绪，正在跳转至 ${targetOrigin}`, `New port ready; redirecting to ${targetOrigin}`))
        window.setTimeout(() => {
          window.location.href = targetUrl
        }, 300)
        return
      }
    } catch {
      sawDowntime = true
    }
    await new Promise((resolve) => window.setTimeout(resolve, 700))
  }

  if (!alive) return
  restarting.value = false
  restartMessage.value = ''
  toast.show(
    options.sameOrigin
      ? t('等待服务重启超时，请手动刷新页面检查。', 'Timed out waiting for restart; please reload manually.')
      : t(`请手动访问新地址：${targetOrigin}`, `Please open the new address manually: ${targetOrigin}`),
  )
}

async function saveConfig(restartNow: boolean) {
  if (busy.value) return
  const host = hostInput.value.trim()
  const port = Number(portInput.value)
  if (!host) {
    toast.show(t('请输入有效的监听主机地址', 'Enter a valid listen host'))
    return
  }
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    toast.show(t('端口号必须为 1–65535 的整数', 'Port must be an integer between 1 and 65535'))
    return
  }

  const prev = service.value
  const samePort = !prev || port === prev.port
  const sameHost = !prev || host === prev.host

  const execute = async () => {
    const res = await configTask.run(host, port, restartNow)
    if (!res.ok) return
    if (res.value.restarting) {
      const sameOrigin = typeof window !== 'undefined'
        && (window.location.port ? Number(window.location.port) === res.value.port : samePort)
        && (sameHost || res.value.host === '0.0.0.0' || res.value.host === '::')
      void waitForReconnect({
        previousPid: prev?.pid,
        previousStartedAt: prev?.startedAt,
        targetHost: res.value.host,
        targetPort: res.value.port,
        sameOrigin,
      })
    } else {
      serviceTask.data.value = res.value.service
      syncFormFromOverview(res.value.service)
      toast.show(
        res.value.daemonSynced
          ? t(`配置已保存至 server.json 并同步到后台服务单元（${res.value.host}:${res.value.port}）`, `Saved to server.json and synced daemon unit (${res.value.host}:${res.value.port})`)
          : t(`监听配置已保存（${res.value.host}:${res.value.port}），重启后生效`, `Listen config saved (${res.value.host}:${res.value.port}); restart to apply`),
      )
      emit('updated')
    }
  }

  if (!restartNow) {
    await execute()
    return
  }

  const activeJobNote = prev && prev.activeJobs > 0
    ? t(`当前有 ${prev.activeJobs} 个活跃构建任务，重启会中断它们。`, `${prev.activeJobs} active build job(s) will be interrupted by a restart.`)
    : ''
  await confirm.ask({
    title: t('保存监听配置并重启服务', 'Save listen config & restart'),
    message: t(
      `将把服务端监听地址更新为 ${host}:${port} 并立即重启。${activeJobNote}`,
      `The server will update its listen address to ${host}:${port} and restart immediately. ${activeJobNote}`,
    ),
    detail: t(`目标访问地址：${buildTargetBrowserUrl(host, port)}`, `Target URL: ${buildTargetBrowserUrl(host, port)}`),
    confirmText: t('保存并重启', 'Save & restart'),
    variant: prev && prev.activeJobs > 0 ? 'danger' : 'primary',
    onConfirm: execute,
  })
}

async function restartServerNow() {
  if (busy.value) return
  const prev = service.value
  const targetHost = prev?.configuredHost || hostInput.value.trim() || '127.0.0.1'
  const targetPort = prev?.configuredPort || portInput.value || 3475
  const activeJobNote = prev && prev.activeJobs > 0
    ? t(`当前有 ${prev.activeJobs} 个活跃构建任务，重启将取消这些任务。`, `${prev.activeJobs} active build job(s) will be cancelled.`)
    : t('连接将短暂中断几秒，就绪后界面自动恢复。', 'Connection will pause briefly and reconnect automatically.')

  await confirm.ask({
    title: t('重启 wasmline-ui 服务', 'Restart wasmline-ui server'),
    message: t(`确定立即重启服务端（目标 ${targetHost}:${targetPort}）？${activeJobNote}`, `Restart server now (target ${targetHost}:${targetPort})? ${activeJobNote}`),
    confirmText: t('立即重启', 'Restart now'),
    variant: prev && prev.activeJobs > 0 ? 'danger' : 'primary',
    onConfirm: async () => {
      const res = await restartTask.run()
      if (!res.ok) throw new Error(restartTask.error.value || t('重启请求失败', 'Restart request failed'))
      const sameOrigin = typeof window !== 'undefined'
        && (!window.location.port || Number(window.location.port) === res.value.port)
      void waitForReconnect({
        previousPid: prev?.pid,
        previousStartedAt: prev?.startedAt,
        targetHost: res.value.host,
        targetPort: res.value.port,
        sameOrigin,
      })
    },
  })
}

async function toggleAutostart(enabled: boolean) {
  if (busy.value) return
  const action: DaemonAction = enabled ? 'enable' : 'disable'
  const res = await daemonTask.run(action)
  if (res.ok) {
    toast.show(
      enabled
        ? t('已开启开机/登录自启动', 'Autostart at login enabled')
        : t('已关闭开机/登录自启动（当前服务继续运行）', 'Autostart disabled (current server remains running)'),
    )
    await load()
    emit('updated')
  }
}

async function runDaemonAction(action: DaemonAction) {
  if (busy.value) return
  const host = hostInput.value.trim() || service.value?.configuredHost || '127.0.0.1'
  const port = Number(portInput.value) || service.value?.configuredPort || 3475
  const prev = service.value

  const meta: Record<DaemonAction, { title: string; message: string; confirmText: string; danger?: boolean }> = {
    install: {
      title: t('安装后台用户服务并开启自启', 'Install background service & autostart'),
      message: t(`将写入用户级服务单元并启用登录自启动（监听 ${host}:${port}）；若当前由前台运行则自动平滑移交端口给后台服务。`, `Installs the user service unit with login autostart on ${host}:${port}, seamlessly handing off the port if running in foreground.`),
      confirmText: t('安装并启用', 'Install & enable'),
    },
    uninstall: {
      title: t('移除后台服务单元（保留当前运行）', 'Remove service unit (keep running)'),
      message: t('将取消开机/登录自启并删除系统服务单元文件，不会强杀当前正在运行的 wasmline-ui 页面进程（如需停止请点击「停止服务」）。', 'Disables login autostart and removes the unit file without killing your active wasmline-ui session (use Stop to shut down).'),
      confirmText: t('移除服务单元', 'Remove unit'),
      danger: true,
    },
    enable: {
      title: t('开启自启动', 'Enable autostart'),
      message: t('开启登录后自动启动 wasmline-ui 后台服务。', 'Enable starting wasmline-ui automatically at login.'),
      confirmText: t('开启', 'Enable'),
    },
    disable: {
      title: t('关闭自启动', 'Disable autostart'),
      message: t('关闭登录后自动启动，不会停止当前运行的 wasmline-ui。', 'Disable autostart without stopping the running server.'),
      confirmText: t('关闭', 'Disable'),
    },
    start: {
      title: t('启动后台用户服务', 'Start background user service'),
      message: t('通过系统服务管理器启动已安装的 wasmline-ui 后台服务；若当前前台进程占用同一端口将自动无感移交。', 'Starts the installed user service, seamlessly handing off the port if currently served from foreground.'),
      confirmText: t('启动', 'Start'),
    },
    stop: {
      title: t('停止后台用户服务', 'Stop background user service'),
      message: t('停止系统后台服务。若当前页面运行在后台服务进程内，停止后页面将暂时无法访问。', 'Stops the background service. If this page is served by the daemon, it will become unreachable until started again.'),
      confirmText: t('停止服务', 'Stop'),
      danger: true,
    },
    restart: {
      title: t('重启后台用户服务', 'Restart background user service'),
      message: t('通过 systemd / launchd 重启后台服务并加载最新监听配置。', 'Restarts the daemon via systemd / launchd with the latest endpoint configuration.'),
      confirmText: t('重启服务', 'Restart'),
    },
  }

  const copyMeta = meta[action]
  await confirm.ask({
    title: copyMeta.title,
    message: copyMeta.message,
    confirmText: copyMeta.confirmText,
    variant: copyMeta.danger ? 'danger' : 'primary',
    onConfirm: async () => {
      const res = await daemonTask.run(action, host, port)
      if (!res.ok) throw new Error(daemonTask.error.value || t('后台服务操作失败', 'Daemon operation failed'))
      toast.show(res.value.message)
      if (res.value.restarting) {
        const sameOrigin = typeof window !== 'undefined' && (!window.location.port || Number(window.location.port) === port)
        void waitForReconnect({
          previousPid: prev?.pid,
          previousStartedAt: prev?.startedAt,
          targetHost: host,
          targetPort: port,
          sameOrigin,
        })
      } else if (!res.value.stopping) {
        await load()
        emit('updated')
      }
    },
  })
}

onMounted(load)
onBeforeUnmount(() => {
  alive = false
})
</script>

<template>
  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('端口、后台服务与重启', 'Port, daemon service & restart') }}</h2>
        <span class="wl-section-sub">{{ t('参考 Magpie 的运行控制方式：可视化调整监听地址与端口、管理本机用户级后台服务并一键优雅重启。', 'Configure listen address & port, manage the local user daemon (systemd / launchd), and gracefully restart the server.') }}</span>
      </div>
      <div class="wl-btn-row-tight">
        <WlButton variant="outlined" size="sm" icon="refresh" :loading="serviceTask.pending.value" :disabled="restarting" @click="load">
          {{ t('刷新状态', 'Refresh') }}
        </WlButton>
        <WlButton variant="tonal" size="sm" icon="power" :loading="restartTask.pending.value || restarting" :disabled="busy || !service" @click="restartServerNow">
          {{ restarting ? t('正在重启…', 'Restarting…') : t('重启服务端', 'Restart server') }}
        </WlButton>
      </div>
    </div>

    <WlErrorState v-if="error" :title="t('服务控制请求失败', 'Service control request failed')" :message="error" @retry="load" />

    <Transition name="wl-panel">
      <div v-if="service?.portFallback" class="wl-info-box" role="status">
        {{
          t(
            `首选端口 ${service.requestedPort} 已被占用，服务端已自动回退到可用端口 ${service.port} 运行。`,
            `Preferred port ${service.requestedPort} was already in use; the server automatically fell back to port ${service.port}.`,
          )
        }}
      </div>
    </Transition>

    <Transition name="wl-panel">
      <div v-if="restarting && restartMessage" class="wl-info-box wl-row" role="status">
        <span class="wl-spinner" aria-hidden="true"></span>
        <span>{{ restartMessage }}</span>
      </div>
    </Transition>

    <WlSkeleton v-if="serviceTask.pending.value && !service" variant="kpi" :count="3" />

    <template v-if="service">
      <div class="wl-kpi-grid">
        <WlKpiCard
          :label="t('当前监听端点', 'Active listen endpoint')"
          icon="wifi"
          :value="`${service.host}:${service.port}`"
          size="sm"
          :sub="service.lanEnabled ? t('局域网可访问 (LAN)', 'LAN accessible') : t('仅本机回环访问 (Local)', 'Localhost only')"
        />
        <WlKpiCard
          :label="t('进程 PID 与运行时长', 'Process PID & uptime')"
          icon="clock"
          :value="`PID ${service.pid}`"
          size="sm"
          :sub="t(`已运行 ${formatUptime(service.uptimeSeconds)} · 活跃任务 ${service.activeJobs}`, `Up ${formatUptime(service.uptimeSeconds)} · ${service.activeJobs} active jobs`)"
        />
        <WlKpiCard
          :label="t('用户后台服务', 'User daemon service')"
          icon="server"
          :value="daemonStatusBadge.label"
          size="sm"
          :sub="service.daemon.supported ? `${service.daemon.manager} · ${service.daemon.unitName}` : t('仅支持 Linux / macOS', 'Linux / macOS only')"
        />
      </div>

      <!-- 1. Listen host & port -->
      <div class="wl-form-section">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h3 class="wl-form-section-title">{{ t('1. 监听地址与端口', '1. Listen address & port') }}</h3>
            <span class="wl-section-sub">{{ t('保存后写入 server.json；若已安装后台服务会自动同步服务单元。修改端口后重启并自动跳转至新地址。', 'Persisted to server.json and synced to any installed user daemon unit. Changing the port redirects automatically after restart.') }}</span>
          </div>
          <div class="wl-btn-row-tight">
            <Transition name="wl-pill-pop">
              <WlBadge v-if="service.pendingRestart" variant="warning" dot>
                {{ t(`待重启生效 (${service.configuredHost}:${service.configuredPort})`, `Pending restart (${service.configuredHost}:${service.configuredPort})`) }}
              </WlBadge>
            </Transition>
            <WlButton variant="text" size="sm" icon="copy" @click="copy(service.url, t('访问地址', 'Service URL'))">
              {{ service.url }}
            </WlButton>
          </div>
        </div>

        <div class="wl-service-mode-row">
          <span class="wl-field-label">{{ t('监听范围', 'Bind scope') }}</span>
          <div
            class="wl-batch-toggle"
            :class="{ 'is-all': isLocalMode, 'is-none': isLanMode }"
            role="group"
            :aria-label="t('监听范围切换', 'Bind scope toggle')"
          >
            <span class="wl-batch-toggle-thumb" aria-hidden="true"></span>
            <button
              type="button"
              class="wl-batch-toggle-btn"
              :class="{ 'is-active': isLocalMode }"
              :disabled="busy"
              :aria-pressed="isLocalMode"
              @click="setListenMode('local')"
            >
              <WlIcon name="shield" :size="13" />
              <span>{{ t('仅本机 (127.0.0.1)', 'Local (127.0.0.1)') }}</span>
            </button>
            <button
              type="button"
              class="wl-batch-toggle-btn"
              :class="{ 'is-active': isLanMode }"
              :disabled="busy"
              :aria-pressed="isLanMode"
              @click="setListenMode('lan')"
            >
              <WlIcon name="globe" :size="13" />
              <span>{{ t('局域网 (0.0.0.0)', 'LAN (0.0.0.0)') }}</span>
            </button>
          </div>
        </div>

        <div class="wl-form-grid">
          <div class="wl-field">
            <label class="wl-field-label">{{ t('监听主机 (Host)', 'Listen host') }}</label>
            <WlInput
              v-model="hostInput"
              :disabled="busy"
              :aria-label="t('监听主机', 'Listen host')"
              placeholder="127.0.0.1"
            />
            <span class="wl-field-hint">{{ t('支持 IPv4 / IPv6（如 127.0.0.1、0.0.0.0、::1）。局域网访问建议同时启用 API token。', 'Supports IPv4 / IPv6 (e.g. 127.0.0.1, 0.0.0.0, ::1). Configure an API token when exposing on LAN.') }}</span>
          </div>
          <div class="wl-field">
            <label class="wl-field-label">{{ t('监听端口 (Port)', 'Listen port') }}</label>
            <WlNumberInput
              v-model="portInput"
              :min="1"
              :max="65535"
              :disabled="busy"
              :aria-label="t('监听端口', 'Listen port')"
            />
            <div class="wl-port-chips">
              <span class="wl-field-hint">{{ t('常用端口：', 'Quick ports:') }}</span>
              <button
                v-for="p in quickPorts"
                :key="p"
                type="button"
                class="wl-port-chip wl-mono"
                :class="{ 'is-active': portInput === p }"
                :disabled="busy"
                @click="portInput = p"
              >
                {{ p }}{{ p === 3475 ? t(' (默认)', ' (default)') : '' }}
              </button>
            </div>
          </div>
        </div>

        <div class="wl-form-actions">
          <p class="wl-mono">{{ service.configPath }}</p>
          <div class="wl-btn-row-tight">
            <WlButton
              variant="outlined"
              size="sm"
              icon="check"
              :loading="configTask.pending.value && !restarting"
              :disabled="busy || (!configDirty && !service.pendingRestart)"
              @click="saveConfig(false)"
            >
              {{ t('仅保存配置', 'Save only') }}
            </WlButton>
            <WlButton
              variant="primary"
              size="sm"
              icon="power"
              :loading="restarting"
              :disabled="busy"
              @click="saveConfig(true)"
            >
              {{ t('保存并重启生效', 'Save & restart') }}
            </WlButton>
          </div>
        </div>
      </div>

      <!-- 2. Background user daemon management -->
      <div class="wl-form-section">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h3 class="wl-form-section-title">{{ t('2. 后台服务与开机自启（Daemon）', '2. Background service & autostart (Daemon)') }}</h3>
            <span class="wl-section-sub">
              <WlTextTransition :text="service.daemon.detail" />
            </span>
          </div>
          <div class="wl-row">
            <WlBadge :variant="daemonStatusBadge.variant" dot>{{ daemonStatusBadge.label }}</WlBadge>
            <WlBadge v-if="service.daemon.runningUnderDaemon" variant="info">{{ t('当前由后台服务托管', 'Running under daemon') }}</WlBadge>
          </div>
        </div>

        <WlSwitch
          v-if="service.daemon.supported && service.daemon.installed"
          :model-value="service.daemon.enabled"
          :disabled="busy"
          :label="t('开机 / 登录时自动启动（仅控制自启，不中断当前运行）', 'Start automatically at login (does not stop current server)')"
          :description="t('关闭后下次登录不再自动拉起；卸载服务单元同样保留当前运行的 wasmline-ui。', 'Turning this off prevents auto-launch on next login while keeping your active session alive.')"
          @update:model-value="toggleAutostart"
        />

        <dl v-if="service.daemon.supported" class="wl-kv">
          <div class="wl-kv-item"><dt>{{ t('服务管理器', 'Service manager') }}</dt><dd class="wl-mono">{{ service.daemon.manager }} · {{ service.daemon.unitName }}</dd></div>
          <div class="wl-kv-item"><dt>{{ t('开机 / 登录自启', 'Autostart at login') }}</dt><dd><WlBadge :variant="service.daemon.enabled ? 'success' : 'neutral'" dot>{{ service.daemon.enabled ? t('已启用', 'Enabled') : t('未启用', 'Disabled') }}</WlBadge></dd></div>
          <div v-if="service.daemon.unitPath" class="wl-kv-item is-wide"><dt>{{ t('单元文件路径', 'Unit file path') }}</dt><dd class="wl-mono">{{ service.daemon.unitPath }}</dd></div>
          <div class="wl-kv-item is-wide"><dt>{{ t('可执行文件', 'Executable') }}</dt><dd class="wl-mono">{{ service.executablePath }}</dd></div>
        </dl>

        <div v-if="service.daemon.supported" class="wl-form-actions">
          <p>{{ t('也可在终端使用 wasmline-ui daemon install / restart / status 管理。', 'Also controllable via CLI: wasmline-ui daemon install / restart / status.') }}</p>
          <div class="wl-btn-row-tight">
            <template v-if="!service.daemon.installed">
              <WlButton variant="primary" size="sm" icon="download" :loading="daemonTask.pending.value" :disabled="busy" @click="runDaemonAction('install')">
                {{ t('安装并启用后台服务', 'Install & enable daemon') }}
              </WlButton>
            </template>
            <template v-else>
              <WlButton v-if="!service.daemon.active" variant="primary" size="sm" icon="play" :loading="daemonTask.pending.value" :disabled="busy" @click="runDaemonAction('start')">
                {{ t('启动服务', 'Start') }}
              </WlButton>
              <WlButton v-if="service.daemon.active" variant="tonal" size="sm" icon="refresh" :loading="daemonTask.pending.value" :disabled="busy" @click="runDaemonAction('restart')">
                {{ t('重启后台服务', 'Restart daemon') }}
              </WlButton>
              <WlButton v-if="service.daemon.active" variant="outlined" size="sm" icon="stop" :loading="daemonTask.pending.value" :disabled="busy" @click="runDaemonAction('stop')">
                {{ t('停止服务', 'Stop') }}
              </WlButton>
              <WlButton variant="danger" size="sm" icon="delete" :loading="daemonTask.pending.value" :disabled="busy" @click="runDaemonAction('uninstall')">
                {{ t('卸载服务', 'Uninstall') }}
              </WlButton>
            </template>
          </div>
        </div>
        <p v-else class="wl-info-box">
          {{ t('当前运行环境不支持 systemd --user 或 launchd，可使用容器或命令行参数（--host / --port）托管进程。', 'Current platform does not support systemd --user or launchd; manage the process with a container or --host / --port flags.') }}
        </p>
      </div>
    </template>
  </section>
</template>

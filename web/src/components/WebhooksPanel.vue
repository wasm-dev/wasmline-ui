<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlCheckGroup, WlErrorState, WlInput, WlSwitch, WlTable, type TableColumn } from './ui'
import { api } from '../api/services'
import type { WebhookConfig, WebhookDelivery } from '../api/types'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { formatTime } from '../utils/format'
import { t } from '../i18n'

const EVENT_OPTIONS = [
  { label: 'build.succeeded', value: 'build.succeeded' },
  { label: 'build.failed', value: 'build.failed' },
  { label: 'build.cancelled', value: 'build.cancelled' },
  { label: 'manifest.signed', value: 'manifest.signed' },
  { label: 'compiler.installed', value: 'compiler.installed' },
]

const toast = useToastStore()
const { confirm } = useConfirm()

const listTask = useAsyncTask((signal) => api.webhooks.list(signal))
const saveTask = useAsyncTask((signal, payload: { name: string; url: string; secret?: string; events: string[]; enabled: boolean }) =>
  api.webhooks.create(payload, signal),
)
const toggleTask = useAsyncTask((signal, hook: WebhookConfig, enabled: boolean) =>
  api.webhooks.update(hook.id, { name: hook.name, url: hook.url, events: hook.events, enabled }, signal),
)
const deleteTask = useAsyncTask((signal, id: string) => api.webhooks.remove(id, signal))
const testTask = useAsyncTask((signal, id: string) => api.webhooks.test(id, signal))
const deliveriesTask = useAsyncTask((signal, id: string) => api.webhooks.deliveries(id, signal))

const name = ref('')
const url = ref('')
const secret = ref('')
const events = ref<string[]>(['build.succeeded', 'build.failed', 'manifest.signed'])
const enabled = ref(true)
const selectedHook = ref<WebhookConfig | null>(null)
const testingId = ref('')

const hooks = computed(() => listTask.data.value?.webhooks || [])
const deliveries = computed<WebhookDelivery[]>(() => deliveriesTask.data.value?.deliveries || [])
const error = computed(() =>
  [listTask.error.value, saveTask.error.value, toggleTask.error.value, deleteTask.error.value, testTask.error.value]
    .filter(Boolean)
    .join('\n'),
)

const columns = computed<TableColumn[]>(() => [
  { key: 'name', label: t('名称', 'Name'), sortable: true },
  { key: 'url', label: 'URL', mono: true },
  { key: 'events', label: t('事件', 'Events'), format: (v) => (Array.isArray(v) && v.length ? v.join(', ') : '*') },
  { key: 'enabled', label: t('状态', 'Status'), compact: true },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])

const deliveryColumns = computed<TableColumn[]>(() => [
  { key: 'createdAt', label: t('时间', 'Time'), compact: true, format: (v) => formatTime(v) },
  { key: 'event', label: t('事件', 'Event'), compact: true },
  { key: 'ok', label: t('结果', 'Status'), compact: true },
  { key: 'durationMs', label: t('耗时', 'Latency'), align: 'right', format: (v) => `${v} ms` },
  { key: 'error', label: t('详情', 'Detail') },
])

async function load() {
  await listTask.run()
}

async function createHook() {
  if (!name.value.trim() || !url.value.trim()) return
  const res = await saveTask.run({
    name: name.value.trim(),
    url: url.value.trim(),
    secret: secret.value.trim() || undefined,
    events: events.value,
    enabled: enabled.value,
  })
  if (res.ok) {
    name.value = ''
    url.value = ''
    secret.value = ''
    toast.show(t('Webhook 已创建', 'Webhook created'), { variant: 'success' })
    await load()
  }
}

async function toggleHook(hook: WebhookConfig) {
  const res = await toggleTask.run(hook, !hook.enabled)
  if (res.ok) await load()
}

async function pingHook(hook: WebhookConfig) {
  testingId.value = hook.id
  const res = await testTask.run(hook.id)
  testingId.value = ''
  if (res.ok) {
    toast.show(
      res.value.ok
        ? t(`测试发送成功 (HTTP ${res.value.statusCode}, ${res.value.durationMs}ms)`, `Test ping succeeded (HTTP ${res.value.statusCode}, ${res.value.durationMs}ms)`)
        : t(`测试发送失败：${res.value.error || 'HTTP error'}`, `Test ping failed: ${res.value.error || 'HTTP error'}`),
      { variant: res.value.ok ? 'success' : 'error' },
    )
    if (selectedHook.value?.id === hook.id) await deliveriesTask.run(hook.id)
  }
}

async function inspectDeliveries(hook: WebhookConfig) {
  selectedHook.value = hook
  await deliveriesTask.run(hook.id)
}

async function removeHook(hook: WebhookConfig) {
  await confirm({
    title: t('删除 Webhook', 'Delete webhook'),
    message: t('删除后将同时清除该 Webhook 的投递历史。', 'Deleting removes this webhook and its delivery history.'),
    detail: `${hook.name} · ${hook.url}`,
    confirmText: t('删除', 'Delete'),
    variant: 'danger',
    onConfirm: async () => {
      const res = await deleteTask.run(hook.id)
      if (!res.ok) throw new Error(deleteTask.error.value || t('删除失败', 'Delete failed'))
      if (selectedHook.value?.id === hook.id) selectedHook.value = null
      toast.show(t('Webhook 已删除', 'Webhook deleted'), { variant: 'success' })
      await load()
    },
  })
}

onMounted(load)
</script>

<template>
  <WlErrorState v-if="error" :title="t('Webhook 操作失败', 'Webhook operation failed')" :message="error" @retry="load" />

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('新增事件 Webhook', 'Add event webhook') }}</h2>
        <span class="wl-section-sub">{{ t('支持 HMAC-SHA256 (X-Wasmline-Signature-256) 签名验证；密钥仅保存于服务端，不回显给浏览器。', 'Supports HMAC-SHA256 (X-Wasmline-Signature-256) signatures; secrets stay server-side and are never returned to browsers.') }}</span>
      </div>
    </div>
    <div class="wl-form-grid">
      <div class="wl-field">
        <label class="wl-field-label">{{ t('名称', 'Name') }}</label>
        <WlInput v-model="name" :placeholder="t('例如 CI 发布通知', 'e.g. CI release notifier')" clearable />
      </div>
      <div class="wl-field">
        <label class="wl-field-label">{{ t('回调 URL (HTTP/HTTPS)', 'Callback URL (HTTP/HTTPS)') }}</label>
        <WlInput v-model="url" placeholder="https://example.com/webhooks/wasmline" clearable />
      </div>
      <div class="wl-field wl-span-2">
        <label class="wl-field-label">{{ t('HMAC 签名密钥（可选）', 'HMAC signing secret (optional)') }}</label>
        <WlInput v-model="secret" type="password" :placeholder="t('留空则不附带 X-Wasmline-Signature-256 头', 'Leave blank to omit X-Wasmline-Signature-256 header')" />
      </div>
      <div class="wl-field wl-span-2">
        <label class="wl-field-label">{{ t('订阅事件', 'Subscribed events') }}</label>
        <WlCheckGroup v-model="events" :options="EVENT_OPTIONS" show-select-all />
      </div>
    </div>
    <div class="wl-form-actions">
      <WlSwitch v-model="enabled" :label="t('创建后立即启用', 'Enable immediately')" />
      <WlButton variant="primary" icon="plus" :loading="saveTask.pending.value" :disabled="!name.trim() || !url.trim()" @click="createHook">
        {{ t('添加 Webhook', 'Add webhook') }}
      </WlButton>
    </div>
  </section>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('已配置 Webhooks', 'Configured webhooks') }}</h2>
        <span class="wl-section-sub">{{ hooks.length }} {{ t('个端点', 'endpoints') }}</span>
      </div>
      <WlButton variant="outlined" size="sm" icon="refresh" :loading="listTask.pending.value" @click="load">{{ t('刷新', 'Refresh') }}</WlButton>
    </div>
    <WlTable
      :columns="columns"
      :rows="hooks"
      row-key="id"
      :loading="listTask.pending.value"
      searchable
      :empty-text="t('还没有配置 Webhook', 'No webhooks configured')"
      :empty-description="t('添加 HTTP 回调地址即可在构建完成、签名发布或编译器安装时自动通知外部系统。', 'Add an HTTP endpoint to notify external systems on build completion, manifest signing, or compiler installs.')"
    >
      <template #cell-name="{ row }">
        <div class="wl-row">
          <span>{{ row.name }}</span>
          <WlBadge v-if="row.hasSecret" variant="info" size="sm">HMAC</WlBadge>
        </div>
      </template>
      <template #cell-enabled="{ row }">
        <WlBadge :variant="row.enabled ? 'success' : 'neutral'" dot>{{ row.enabled ? t('启用', 'Enabled') : t('停用', 'Disabled') }}</WlBadge>
      </template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row-tight">
          <WlButton variant="tonal" size="sm" icon="refresh" :loading="testingId === row.id" @click="pingHook(row as WebhookConfig)">{{ t('测试', 'Test') }}</WlButton>
          <WlButton variant="outlined" size="sm" icon="clock" @click="inspectDeliveries(row as WebhookConfig)">{{ t('投递记录', 'History') }}</WlButton>
          <WlButton variant="text" size="sm" @click="toggleHook(row as WebhookConfig)">{{ row.enabled ? t('停用', 'Disable') : t('启用', 'Enable') }}</WlButton>
          <WlButton variant="text" size="sm" icon="delete" :aria-label="t('删除', 'Delete')" @click="removeHook(row as WebhookConfig)" />
        </div>
      </template>
    </WlTable>
  </section>

  <section v-if="selectedHook" class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('投递记录', 'Delivery history') }} · {{ selectedHook.name }}</h2>
        <span class="wl-section-sub wl-mono">{{ selectedHook.url }}</span>
      </div>
      <WlButton variant="outlined" size="sm" icon="refresh" :loading="deliveriesTask.pending.value" @click="deliveriesTask.run(selectedHook.id)">{{ t('刷新', 'Refresh') }}</WlButton>
    </div>
    <WlTable :columns="deliveryColumns" :rows="deliveries" row-key="id" :loading="deliveriesTask.pending.value" :page-size="10" :empty-text="t('暂无投递记录', 'No deliveries yet')">
      <template #cell-ok="{ row }">
        <WlBadge :variant="row.ok ? 'success' : 'error'" dot>{{ row.ok ? `HTTP ${row.statusCode}` : (row.statusCode ? `HTTP ${row.statusCode}` : t('失败', 'Failed')) }}</WlBadge>
      </template>
    </WlTable>
  </section>
</template>

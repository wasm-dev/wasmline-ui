import type { ArtifactBackend, BuildRequest, ExecutionModel, InvocationProtocol } from '../../api/types'
import { splitValues } from '../../utils/build'

export interface BuildFormValues {
  executionModel: ExecutionModel
  invocationProtocol: InvocationProtocol
  exportName: string
  generations: string
  targets: string[]
  backends: string[]
  autoDownload: boolean
  publishRawWasm: boolean
  maxParallel: number
}

export function protocolsFor(model: ExecutionModel): InvocationProtocol[] {
  return model === 'COMPONENT_MODEL' ? ['COMPONENT_EXPORT', 'WASMLINE_SERVICE'] : ['WASMLINE_SERVICE', 'RAW_EXPORT']
}

export function createBuildRequest(values: BuildFormValues): BuildRequest {
  if (!protocolsFor(values.executionModel).includes(values.invocationProtocol)) throw new Error('调用协议与执行模型不匹配')
  if (!Number.isInteger(values.maxParallel) || values.maxParallel < 1 || values.maxParallel > 16) throw new Error('并发编译数必须是 1–16 的整数')
  if (values.backends.some((value) => value !== 'CRANELIFT' && value !== 'PULLEY')) throw new Error('Backend 必须是 CRANELIFT 或 PULLEY')
  return {
    executionModel: values.executionModel,
    invocationProtocol: values.invocationProtocol,
    exportName: values.exportName.trim() || undefined,
    generations: splitValues(values.generations).length ? splitValues(values.generations) : ['current'],
    targets: [...new Set(values.targets)],
    backends: [...new Set(values.backends)] as ArtifactBackend[],
    autoDownload: values.autoDownload,
    publishRawWasm: values.publishRawWasm,
    maxParallel: values.maxParallel,
  }
}

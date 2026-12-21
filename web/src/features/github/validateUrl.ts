import { t } from '../../i18n'

export function validateGitHubUrl(input: string): string {
  const value = input.trim()
  if (!value) throw new Error(t('请输入 GitHub HTTPS 地址', 'Enter a GitHub HTTPS URL'))
  let url: URL
  try { url = new URL(value) } catch { throw new Error(t('地址格式无效，请输入完整 HTTPS URL', 'Invalid URL format. Enter a full HTTPS URL')) }
  if (url.protocol !== 'https:' || !['github.com', 'raw.githubusercontent.com'].includes(url.hostname) || url.href.split('/')[2]?.includes('@') || (url.port && url.port !== '443')) {
    throw new Error(t('只允许 https://github.com 或 https://raw.githubusercontent.com 地址，不接受账号、密码或自定义端口', 'Only https://github.com or https://raw.githubusercontent.com URLs are allowed; credentials and custom ports are not accepted'))
  }
  return value
}

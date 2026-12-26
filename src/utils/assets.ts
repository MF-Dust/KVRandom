import { convertFileSrc } from '@tauri-apps/api/core'

export type AssetKind = 'image' | 'audio' | 'video' | 'asset'

const WINDOWS_ABSOLUTE_RE = /^[a-zA-Z]:[\\/]/
const BUNDLED_ASSET_RE = /^\/(image|sound|video)(\/|$)/

export function resolveAssetUrl(path?: string | null): string {
  const value = String(path || '').trim()
  if (!value) return ''
  if (/^(https?:|data:|blob:)/i.test(value)) return value
  if (WINDOWS_ABSOLUTE_RE.test(value) || value.startsWith('\\\\')) {
    return convertFileSrc(value)
  }
  if (value.startsWith('/')) {
    return BUNDLED_ASSET_RE.test(value) ? value : convertFileSrc(value)
  }
  return `/${value.replace(/^public[\\/]/, '').replace(/\\/g, '/')}`
}

export function resolveAssetCssUrl(path?: string | null): string {
  const url = resolveAssetUrl(path)
  return url ? `url(${JSON.stringify(url)})` : ''
}

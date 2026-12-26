// TypeScript wrapper around the upstream ba-frontend-style host adapter.
// The adapter and vendored engine stay unmodified under src/ba/assets/.
// @ts-expect-error The upstream adapter is plain JavaScript without type declarations.
import { install } from './assets/ba-effects-upstream.js'

export interface BaEffectsHandle {
  ready: () => Promise<unknown>
  clear: () => void
  emit: (x: number, y: number) => Promise<void>
  setEnabled: (value: boolean) => void
  destroy: () => void
}

export function installBaEffects(): BaEffectsHandle {
  return install({ root: document }) as BaEffectsHandle
}

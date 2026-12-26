import { mount, flushPromises } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { describe, expect, it, vi, beforeEach } from 'vitest'
import { useRecruitPools } from './useRecruitPools'
import { appApi } from '../api/appApi'
import type { AppConfig, RecruitPool } from '@/types'
import { createDefaultConfig } from '../configDefaults'

vi.mock('../api/audioApi', () => ({
  audioApi: {
    playClickSoundSafely: vi.fn(),
  },
}))

vi.mock('../api/appApi', () => ({
  appApi: {
    getConfig: vi.fn().mockResolvedValue({
      studentList: [
        { name: '阿罗娜', weight: 1 },
        { name: '白子', weight: 2 },
      ],
      recruitConfig: {},
      recruitPools: [
        {
          id: 'pool_a',
          name: 'A',
          rateBoostStudents: [{ studentName: '阿罗娜', boostMultiplier: 4 }],
        },
      ],
    }),
    onConfigUpdated: vi.fn(() => vi.fn()),
  },
}))

type RecruitPoolsState = ReturnType<typeof useRecruitPools>

const createPool = (overrides: Partial<RecruitPool>): RecruitPool => ({
  id: 'pool_a',
  name: 'A',
  tabName: 'A',
  tabType: 'gacha',
  startTime: '',
  endTime: '',
  gachaType: 'gacha',
  description: '',
  buttonText1: '',
  buttonText2: '',
  buttonCost1: '',
  buttonCost2: '',
  rateBoostStudents: [],
  ...overrides,
})

describe('useRecruitPools', () => {
  let state: RecruitPoolsState

  beforeEach(() => {
    vi.clearAllMocks()
  })

  const mountComposable = async () => {
    const Wrapper = defineComponent({
      setup() {
        state = useRecruitPools()
        return () => null
      },
    })
    mount(Wrapper)
    await flushPromises()
  }

  it('uses rate boost maps for sorting and probability calculation', async () => {
    await mountComposable()

    expect(state.sortedStudents.value.map((student) => student.name)).toEqual(['阿罗娜', '白子'])
    expect(state.getBoostMultiplier('阿罗娜')).toBe(4)
    expect(state.calculateProb('阿罗娜', 1)).toBe('73.88')
    expect(state.calculateProb('白子', 2)).toBe('26.12')
  })

  it('clamps the active pool when a config update removes pools', async () => {
    await mountComposable()

    state.pools.value = [
      createPool({ id: 'pool_a', name: 'A' }),
      createPool({ id: 'pool_b', name: 'B' }),
    ]
    state.activePoolIndex.value = 1

    const listener = vi.mocked(appApi.onConfigUpdated).mock.calls[0]?.[0]
    expect(listener).toBeTypeOf('function')
    listener?.({
      ...createDefaultConfig(),
      studentList: [],
      recruitPools: [createPool({ id: 'pool_a', name: 'A' })],
    } as AppConfig)

    expect(state.activePoolIndex.value).toBe(0)
    expect(state.currentPool.value?.id).toBe('pool_a')
  })

  it('ignores out-of-range pool switching', async () => {
    await mountComposable()

    state.switchPool(3)

    expect(state.activePoolIndex.value).toBe(0)
  })
})

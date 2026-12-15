import type { MpcLiveState } from '@shared/types/mpc'

export class MpcStore {
  state = $state<MpcLiveState>({
    connected: false,
    state: 'disconnected',
    positionMs: 0,
    durationMs: 0,
    positionFormatted: '0:00',
    durationFormatted: '0:00',
    percent: 0,
    playbackRate: 1.0,
    volume: 100,
    muted: false,
    alwaysOnTop: false,
    autoplayNext: true
  })

  get isPlaying() {
    return this.state.state === 'playing'
  }

  get isPaused() {
    return this.state.state === 'paused'
  }

  get isConnected() {
    return this.state.connected
  }

  get progressPercent() {
    return this.state.percent
  }

  private unsubscribe: (() => void) | null = null

  startListening() {
    if (this.unsubscribe) return
    this.unsubscribe = window.api.onMpcStateUpdate((newState: MpcLiveState) => {
      this.state = newState
    })
  }

  stopListening() {
    if (this.unsubscribe) {
      this.unsubscribe()
      this.unsubscribe = null
    }
  }

  setAutoplayNext(value: boolean) {
    this.state.autoplayNext = value
  }
}

export const mpcStore = new MpcStore()

export function useMpcStore() {
  return mpcStore
}


<script setup lang="ts">
  import { usePickCountDialog } from '../composables/usePickCountDialog'

  const {
    count,
    playMusic,
    isLeaving,
    canDecrease,
    canIncrease,
    overlayStyle,
    panelStyle,
    titleText,
    minButtonText,
    maxButtonText,
    cancelButtonText,
    confirmButtonText,
    musicLabelText,
    rangeHintText,
    allowMusicToggle,
    increaseCount,
    decreaseCount,
    setMinCount,
    setMaxCount,
    handleCancel,
    handleConfirm,
  } = usePickCountDialog()
</script>

<template>
  <div class="pick-overlay ba-theme" :class="{ 'is-leaving': isLeaving }" :style="overlayStyle">
    <div
      class="pick-panel ba-dialog"
      :style="panelStyle"
      role="dialog"
      aria-modal="true"
      aria-labelledby="pick-count-title"
    >
      <div class="ba-dialog__header">
        <h1 id="pick-count-title" class="pick-title ba-heading">{{ titleText }}</h1>
      </div>

      <div class="ba-dialog__body">
        <div class="ba-stepper pick-stepper">
          <button
            class="ba-button pick-stepper-limit"
            :disabled="isLeaving || !canDecrease"
            @click="setMinCount"
          >
            {{ minButtonText }}
          </button>
          <button
            class="ba-button ba-stepper__sign"
            :disabled="isLeaving || !canDecrease"
            aria-label="减少～"
            @click="decreaseCount"
          >
            −
          </button>
          <span class="ba-stepper__value pick-count-value">
            <input :value="count" type="text" readonly aria-label="当前点名人数" tabindex="-1" />
          </span>
          <button
            class="ba-button ba-stepper__sign"
            :disabled="isLeaving || !canIncrease"
            aria-label="增加！"
            @click="increaseCount"
          >
            ＋
          </button>
          <button
            class="ba-button pick-stepper-limit"
            :disabled="isLeaving || !canIncrease"
            @click="setMaxCount"
          >
            {{ maxButtonText }}
          </button>
          <p class="ba-stepper__message pick-range-hint">{{ rangeHintText }}</p>
        </div>

        <div class="pick-actions">
          <button class="ba-button ba-button--white" :disabled="isLeaving" @click="handleCancel">
            {{ cancelButtonText }}
          </button>
          <button class="ba-button ba-button--accent" :disabled="isLeaving" @click="handleConfirm">
            {{ confirmButtonText }}
          </button>
        </div>

        <label v-if="allowMusicToggle" class="ba-check pick-music-row">
          <input v-model="playMusic" type="checkbox" :disabled="isLeaving" />
          <span>{{ musicLabelText }}</span>
        </label>
      </div>
    </div>
  </div>
</template>

<style scoped>
  .pick-overlay {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    animation: pick-overlay-fade-in 0.4s ease forwards;
  }

  .pick-overlay.is-leaving {
    animation: pick-overlay-fade-out var(--pick-exit-ms, 400ms) ease forwards;
  }

  .pick-panel {
    position: relative;
    display: flex;
    flex-direction: column;
    width: min(560px, 92vw);
    opacity: 0;
    transform: translateY(18px);
    animation: pick-panel-fly-fade-in 0.4s ease-out forwards;
  }

  .pick-overlay.is-leaving .pick-panel {
    animation: pick-panel-fly-fade-out var(--pick-exit-ms, 400ms) ease-in forwards;
  }

  .pick-title {
    margin: 0;
    letter-spacing: 0.08em;
  }

  .pick-stepper {
    justify-content: center;
    margin-top: 22px;
    gap: 10px;
  }

  .pick-stepper-limit {
    min-width: 76px;
  }

  .pick-count-value {
    width: 88px;
  }

  .pick-count-value input {
    font-size: 2rem;
    font-weight: 700;
  }

  .pick-range-hint {
    margin-top: 3px;
    text-align: center;
  }

  .pick-actions {
    margin-top: 26px;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }

  .pick-actions .ba-button {
    min-height: 52px;
    font-size: 1.1rem;
  }

  .pick-music-row {
    margin-top: 16px;
    color: var(--ba-navy);
    font-size: 0.9rem;
  }

  .pick-music-row input {
    width: 28px;
    height: 28px;
  }

  @keyframes pick-overlay-fade-in {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  @keyframes pick-overlay-fade-out {
    from {
      opacity: 1;
    }
    to {
      opacity: 0;
    }
  }

  @keyframes pick-panel-fly-fade-in {
    from {
      opacity: 0;
      transform: translateY(18px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @keyframes pick-panel-fly-fade-out {
    from {
      opacity: 1;
      transform: translateY(0);
    }
    to {
      opacity: 0;
      transform: translateY(22px);
    }
  }
</style>

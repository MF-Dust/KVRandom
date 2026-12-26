<template>
  <nav class="ba-sidebar-nav">
    <div v-for="group in tabGroups" :key="group.title" class="ba-nav-group">
      <div class="ba-nav-group-title">{{ group.title }}</div>
      <button
        v-for="tab in group.tabs"
        :key="tab.key"
        type="button"
        class="ba-nav-item"
        :class="{ active: activeTab === tab.key }"
        :aria-current="activeTab === tab.key ? 'page' : undefined"
        @click="$emit('switch-tab', tab.key)"
      >
        <span class="ba-nav-icon" aria-hidden="true" v-html="tab.icon"></span>
        <span class="ba-nav-label">{{ tab.label }}</span>
      </button>
    </div>
  </nav>
</template>

<script setup lang="ts">
  import type { PropType } from 'vue'

  type ConfigTab = {
    key: string
    label: string
    icon: string
  }

  type ConfigTabGroup = {
    title: string
    tabs: ConfigTab[]
  }

  defineProps({
    activeTab: {
      type: String,
      required: true,
    },
    tabGroups: {
      type: Array as PropType<ConfigTabGroup[]>,
      required: true,
    },
  })

  defineEmits(['switch-tab'])
</script>

<style scoped>
  .ba-sidebar-nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 0;
  }

  .ba-nav-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ba-nav-group + .ba-nav-group {
    margin-top: 2px;
    padding-top: 8px;
    border-top: 1px solid rgba(70, 99, 151, 0.14);
  }

  .ba-nav-group-title {
    font-size: 11px;
    font-weight: 800;
    color: var(--ba-icon);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    padding: 4px 12px;
    user-select: none;
  }

  .ba-nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 48px;
    padding: 10px 12px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: #24576d;
    font-size: 14px;
    font-weight: 800;
    cursor: pointer;
    transition:
      background var(--ba-press-duration, 167ms) ease,
      color var(--ba-press-duration, 167ms) ease,
      transform var(--ba-press-duration, 167ms) ease;
    position: relative;
    text-align: left;
    white-space: nowrap;
    font-family: inherit;
  }

  .ba-nav-item:hover {
    background: rgba(255, 255, 255, 0.58);
    color: var(--ba-navy);
  }

  .ba-nav-item:active {
    transform: scale(0.98);
  }

  .ba-nav-item.active {
    background: #ffffff;
    color: var(--ba-ink);
    box-shadow: 0 2px 6px rgba(45, 76, 114, 0.14);
  }

  .ba-nav-item:focus-visible {
    outline: 2px solid var(--ba-navy);
    outline-offset: -2px;
  }

  .ba-nav-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    flex-shrink: 0;
  }

  /* Responsive: hide group titles on narrow sidebar */
  @media (max-width: 768px) {
    .ba-nav-group-title {
      display: none;
    }
  }
</style>

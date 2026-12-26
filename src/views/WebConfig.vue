<template>
  <n-config-provider :theme-overrides="baTheme">
    <main
      class="ba-page ba-theme ba-shell"
      :class="{ 'is-compact': config.appearance.compactMode }"
      :style="pageStyle"
    >
      <div class="config-shell">
        <!-- Sidebar -->
        <aside class="ba-sidebar">
          <div class="ba-sidebar-brand">
            <h1 class="ba-brand-title">
              <img class="ba-brand-logo" src="/image/kvrandom-title.png" alt="KVRandom" />
            </h1>
            <p class="ba-brand-subtitle">阿罗娜的设置面板～</p>
          </div>

          <ConfigTabs :active-tab="activeTab" :tab-groups="tabGroups" @switch-tab="switchTab" />

          <div class="ba-sidebar-footer">
            <button
              type="button"
              class="ba-save-btn ba-button ba-button--accent ba-button--block"
              @click="saveConfig"
            >
              <svg
                viewBox="0 0 24 24"
                width="18"
                height="18"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              >
                <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z" />
                <polyline points="17 21 17 13 7 13 7 21" />
                <polyline points="7 3 7 8 15 8" />
              </svg>
              <span>保存设置！</span>
            </button>
          </div>
        </aside>

        <!-- Main content area -->
        <div class="ba-main">
          <!-- Content header -->
          <div class="ba-content-header">
            <h2 class="ba-content-title">{{ currentTabTitle }}</h2>
            <p class="ba-content-hint">{{ currentTabHint }}</p>
          </div>

          <!-- Scrollable content -->
          <form id="config-form" class="ba-content-body" @submit.prevent="saveConfig">
            <div v-if="activeTab === 'list'" key="list" class="ba-tab-content">
              <StudentImportPanel
                v-model:raw-list-text="rawListText"
                :student-count="config.studentList.length"
                @schedule-sync="scheduleTextSync"
                @import-file="handleFileImport"
              />
            </div>

            <div v-else-if="activeTab === 'students'" key="students" class="ba-tab-content">
              <StudentManagerPanel
                @remove-student="removeStudent"
                @reset-weights="resetWeights"
                @add-students="addStudents"
              />
            </div>

            <div v-else-if="activeTab === 'floating'" key="floating" class="ba-tab-content">
              <FloatingSettingsPanel />
            </div>

            <div v-else-if="activeTab === 'appearance'" key="appearance" class="ba-tab-content">
              <AppearanceSettingsPanel />
            </div>

            <div v-else-if="activeTab === 'pickCount'" key="pickCount" class="ba-tab-content">
              <PickSettingsPanel />
            </div>

            <div v-else-if="activeTab === 'pickResult'" key="pickResult" class="ba-tab-content">
              <ResultSettingsPanel />
            </div>

            <div
              v-else-if="activeTab === 'recruitGlobal'"
              key="recruitGlobal"
              class="ba-tab-content"
            >
              <RecruitGlobalSettingsPanel />
            </div>

            <div v-else-if="activeTab === 'recruitPools'" key="recruitPools" class="ba-tab-content">
              <RecruitPoolsSettingsPanel />
            </div>

            <div v-else-if="activeTab === 'web'" key="web" class="ba-tab-content">
              <SystemSettingsPanel
                :update-state="updateState"
                @request-admin-elevation="requestAdminElevation"
                @create-admin-startup-task="createAdminStartupTask"
                @check-update="checkUpdate"
              />
            </div>

            <div v-else-if="activeTab === 'about'" key="about" class="ba-tab-content">
              <AboutSettingsPanel
                :app-version="appVersion"
                :is-admin="isAdmin"
                :is-debug-mode="isDebugMode"
              />
            </div>
          </form>

          <!-- Collapsible log panel -->
          <RuntimeLogPanel
            :logs="logs"
            :is-debug-mode="isDebugMode"
            :is-admin="isAdmin"
            :app-version="appVersion"
          />
        </div>
      </div>
    </main>
  </n-config-provider>
</template>

<script setup lang="ts">
  import { computed, defineAsyncComponent, onBeforeUnmount, onMounted } from 'vue'
  import { NConfigProvider } from 'naive-ui'
  import ConfigTabs from '../components/config/ConfigTabs.vue'
  import RuntimeLogPanel from '../components/config/RuntimeLogPanel.vue'
  import { appApi } from '../api/appApi'
  import { useAppConfig } from '../composables/useAppConfig'
  import { useConfigTabs } from '../composables/useConfigTabs'
  import { provideConfigModel } from '../composables/useConfigModel'
  import { useLogStream } from '../composables/useLogStream'
  import { useStudentListSync } from '../composables/useStudentListSync'
  import { useUpdateCheck } from '../composables/useUpdateCheck'
  import { createNaiveThemeOverrides } from '../theme/naiveTheme'

  const AboutSettingsPanel = defineAsyncComponent(
    () => import('../components/config/AboutSettingsPanel.vue')
  )
  const AppearanceSettingsPanel = defineAsyncComponent(
    () => import('../components/config/AppearanceSettingsPanel.vue')
  )
  const FloatingSettingsPanel = defineAsyncComponent(
    () => import('../components/config/FloatingSettingsPanel.vue')
  )
  const PickSettingsPanel = defineAsyncComponent(
    () => import('../components/config/PickSettingsPanel.vue')
  )
  const RecruitGlobalSettingsPanel = defineAsyncComponent(
    () => import('../components/config/RecruitGlobalSettingsPanel.vue')
  )
  const RecruitPoolsSettingsPanel = defineAsyncComponent(
    () => import('../components/config/RecruitPoolsSettingsPanel.vue')
  )
  const ResultSettingsPanel = defineAsyncComponent(
    () => import('../components/config/ResultSettingsPanel.vue')
  )
  const StudentImportPanel = defineAsyncComponent(
    () => import('../components/config/StudentImportPanel.vue')
  )
  const StudentManagerPanel = defineAsyncComponent(
    () => import('../components/config/StudentManagerPanel.vue')
  )
  const SystemSettingsPanel = defineAsyncComponent(
    () => import('../components/config/SystemSettingsPanel.vue')
  )

  const { tabGroups, activeTab, switchTab, getActiveTabMeta } = useConfigTabs()
  const { logs, addLog, startLogStream, stopLogStream } = useLogStream(appApi)
  const {
    config,
    isDebugMode,
    isAdmin,
    appVersion,
    fetchConfig,
    fetchAppInfo,
    saveConfig: saveCurrentConfig,
    requestAdminElevation,
    createAdminStartupTask,
  } = useAppConfig(appApi, addLog)

  provideConfigModel(config)

  const {
    rawListText,
    syncTextToList,
    scheduleTextSync,
    removeStudent,
    addStudents,
    resetWeights,
    handleFileImport,
    stopTextSync,
  } = useStudentListSync(appApi, config, addLog)

  const { updateState, checkUpdate } = useUpdateCheck(appApi, addLog)

  const saveConfig = () => saveCurrentConfig(syncTextToList)

  const activeTabMeta = computed(() => getActiveTabMeta())
  const currentTabTitle = computed(() => activeTabMeta.value?.title || '设置')
  const currentTabHint = computed(
    () => activeTabMeta.value?.hint || '老师，这里可以调整各项设置哦～'
  )
  const pageStyle = computed(() => ({
    '--ba-blue': config.value.appearance.themeColor,
    '--ba-blue-hover': config.value.appearance.themeColor,
    '--ba-yellow': config.value.appearance.accentColor,
    '--ba-yellow-strong': config.value.appearance.accentColor,
    '--ba-accent': config.value.appearance.accentColor,
    '--ba-btn-yellow': config.value.appearance.accentColor,
    '--ba-card-radius': `${config.value.appearance.cardRadiusPx}px`,
    background: config.value.appearance.pageBackground || undefined,
  }))

  const baTheme = computed(() => createNaiveThemeOverrides(config.value.appearance.themeColor))

  onMounted(() => {
    fetchConfig(rawListText)
    startLogStream()
    fetchAppInfo()
  })

  onBeforeUnmount(() => {
    stopTextSync()
    stopLogStream()
  })
</script>

<style>
  /* ============================================
   Blue Archive Settings Page — Global Styles
   ============================================ */

  :root {
    --ba-blue: #72daff;
    --ba-blue-hover: #35b8ee;
    --ba-blue-strong: #2d4c72;
    --ba-blue-soft: #eaf4ff;
    --ba-yellow: #ffd340;
    --ba-yellow-strong: #ffee00;
    --ba-ink: #1a3a5c;
    --ba-muted: #5a7394;
    --ba-sidebar-w: 220px;
  }

  * {
    box-sizing: border-box;
  }

  html,
  body {
    height: 100%;
    margin: 0;
    overflow: hidden;
  }

  /* ---- Page shell ---- */
  .ba-page {
    position: relative;
    height: 100vh;
    font-family: var(
      --ba-font-family,
      'BA Rounded',
      'Noto Sans SC',
      'Noto Sans CJK SC',
      'Microsoft YaHei',
      system-ui,
      sans-serif
    );
    color: var(--ba-ink);
    overflow: hidden;
  }

  .ba-page.is-compact .ba-content-body {
    padding: 14px 20px;
  }

  .ba-page.is-compact .ba-content-header {
    padding: 16px 22px 12px;
  }

  /* ---- Main shell grid ---- */
  .config-shell {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: var(--ba-sidebar-w) 1fr;
    height: 100vh;
    gap: 0;
  }

  /* ============================================
   Sidebar
   ============================================ */
  .ba-sidebar {
    display: flex;
    flex-direction: column;
    background: #c5eafb;
    border-right: 1px solid rgba(70, 99, 151, 0.18);
    padding: 18px 10px;
    gap: 4px;
  }

  .ba-sidebar-brand {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 0 2px 14px;
    border-bottom: 1px solid rgba(70, 99, 151, 0.16);
    margin-bottom: 12px;
  }

  .ba-brand-title {
    margin: 0;
    width: 100%;
    line-height: 0;
  }

  .ba-brand-logo {
    display: block;
    width: min(178px, 100%);
    height: auto;
    margin: 0 auto;
  }

  .ba-brand-subtitle {
    margin: 0;
    color: var(--ba-icon);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
  }

  .ba-sidebar-footer {
    margin-top: auto;
    padding-top: 12px;
    border-top: 1px solid rgba(70, 99, 151, 0.16);
  }

  /* ---- Save button ---- */
  .ba-save-btn {
    width: 100%;
    min-height: 48px;
    font-size: 14px;
  }

  /* ============================================
   Main content area
   ============================================ */
  .ba-main {
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
  }

  .ba-content-header {
    padding: 22px 28px 16px;
    border-bottom: 1px solid rgba(18, 138, 250, 0.06);
    background: rgba(255, 255, 255, 0.72);
    flex-shrink: 0;
  }

  .ba-content-title {
    margin: 0;
    font-size: 22px;
    font-weight: 800;
    color: #0c2d4f;
    letter-spacing: -0.01em;
    position: relative;
    display: inline-block;
  }

  .ba-content-title::after {
    content: '';
    position: absolute;
    left: 0;
    bottom: -4px;
    width: 100%;
    height: 3px;
    border-radius: 2px;
    background: linear-gradient(90deg, var(--ba-blue) 0%, var(--ba-blue-hover) 100%);
    opacity: 0.6;
  }

  .ba-content-hint {
    margin: 8px 0 0;
    font-size: 13px;
    color: var(--ba-muted);
  }

  /* Scrollable form body */
  .ba-content-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 28px;
    scrollbar-width: thin;
    scrollbar-color: #c4ddf5 transparent;
  }

  .ba-content-body::-webkit-scrollbar {
    width: 6px;
  }

  .ba-content-body::-webkit-scrollbar-track {
    background: transparent;
  }

  .ba-content-body::-webkit-scrollbar-thumb {
    background: #c4ddf5;
    border-radius: 3px;
  }

  .ba-content-body::-webkit-scrollbar-thumb:hover {
    background: #9bcfff;
  }

  .ba-tab-content {
    animation: ba-fade-in 0.3s ease;
  }

  @keyframes ba-fade-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  /* ============================================
   Responsive
   ============================================ */
  @media (max-width: 768px) {
    :root {
      --ba-sidebar-w: 64px;
    }

    .ba-brand-subtitle,
    .ba-save-btn span {
      display: none;
    }

    .ba-brand-logo {
      width: 44px;
    }

    .ba-sidebar-brand {
      justify-content: center;
      padding-bottom: 12px;
    }

    .ba-save-btn {
      padding: 12px;
    }

    .ba-content-header {
      padding: 16px 18px 12px;
    }

    .ba-content-body {
      padding: 14px 18px;
    }
  }
</style>

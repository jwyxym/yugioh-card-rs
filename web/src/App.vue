<script setup>
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import ArtworkCropDialog from './ArtworkCropDialog.vue';
import CardField from './CardField.vue';
import { artworkSize, cardSections, sampleFor, templates } from './card-options.js';
import { createRenderer } from './renderer.js';

const drafts = reactive(Object.fromEntries(templates.map(({ id }) => [id, sampleFor(id)])));
const files = reactive({});
const fromHash = () => templates.find(({ id }) => location.hash === `#/${id}`)?.id ?? 'yugioh';
const kind = ref(fromHash());
const data = computed(() => drafts[kind.value]);
const selected = computed(() => templates.find(({ id }) => id === kind.value));
const sections = computed(() => cardSections(kind.value, data.value));
const canHaveArt = computed(() => kind.value !== 'yugioh-back' && !data.value.renderBackSide);
const dimensions = computed(() => kind.value === 'field-center' ? [1488, 2079] : [1394, 2031]);
const outputSize = computed(() => dimensions.value.map((side) => Math.max(1, Math.round(side * data.value.renderScale))).join(' × '));
const mode = ref('form');
const zoom = ref('fit');
const dialog = ref(null);
const fileInput = ref(null);
const jsonInput = ref(null);
const cropRequest = ref(null);
const image = ref('');
const loading = ref(true);
const exporting = ref(false);
const renderError = ref('');
const actionError = ref('');
const feedback = ref('');
const json = ref('');
let renderer;
let revision = 0;
let timer;

function navigate(id) {
  if (kind.value === id) return;
  location.hash = `/${id}`;
  syncHash();
}

function syncHash() {
  const next = fromHash();
  if (kind.value === next) return;
  cropRequest.value = null;
  kind.value = next;
  setMode('form');
  actionError.value = '';
  feedback.value = '';
  replaceImage('');
}

function replaceImage(url) {
  if (image.value) URL.revokeObjectURL(image.value);
  image.value = url;
}

function snapshot() {
  return JSON.parse(JSON.stringify(data.value));
}

function schedule() {
  if (!renderer) return;
  const current = ++revision;
  clearTimeout(timer);
  loading.value = true;
  renderError.value = '';
  timer = setTimeout(async () => {
    try {
      const png = await renderer.render(kind.value, snapshot(), 0.5);
      if (current === revision) replaceImage(URL.createObjectURL(png));
    } catch (error) {
      if (current === revision) {
        replaceImage('');
        renderError.value = error.message;
      }
    } finally {
      if (current === revision) loading.value = false;
    }
  }, 190);
}

watch(data, schedule, { deep: true, flush: 'post' });

onMounted(() => {
  window.addEventListener('hashchange', syncHash);
  try {
    renderer = createRenderer();
    schedule();
  } catch (error) {
    renderError.value = error.message;
    loading.value = false;
  }
});

onBeforeUnmount(() => {
  window.removeEventListener('hashchange', syncHash);
  revision += 1;
  clearTimeout(timer);
  replaceImage('');
  renderer?.close();
});

function applyField(key, value) {
  data.value[key] = value;
}

function setMode(next) {
  if (next === 'json' && mode.value !== 'json') json.value = JSON.stringify(data.value, null, 2);
  mode.value = next;
  actionError.value = '';
}

function restoreSample() {
  cropRequest.value = null;
  drafts[kind.value] = sampleFor(kind.value);
  delete files[kind.value];
  json.value = JSON.stringify(data.value, null, 2);
  actionError.value = '';
  feedback.value = '已恢复示例';
}

function setArtwork(value) {
  cropRequest.value = null;
  delete files[kind.value];
  data.value.artwork = value;
  actionError.value = '';
}

function loadArtwork(file) {
  if (!file || !canHaveArt.value) return;
  actionError.value = '';
  if (!['image/png', 'image/jpeg', 'image/webp'].includes(file.type) && !/\.(png|jpe?g|webp)$/i.test(file.name)) {
    actionError.value = '请选择 PNG、JPEG 或 WebP 图片。';
    return;
  }
  if (file.size > 16 * 1024 * 1024) {
    actionError.value = '主图最大支持 16 MB。';
    return;
  }
  cropRequest.value = { file, kind: kind.value, size: artworkSize(kind.value) };
}

function applyCrop(artwork) {
  const request = cropRequest.value;
  if (!request || request.kind !== kind.value) return;
  data.value.artwork = artwork;
  files[kind.value] = request.file.name;
  cropRequest.value = null;
}

function useJson() {
  actionError.value = '';
  feedback.value = '';
  try {
    const payload = JSON.parse(json.value);
    if (!payload || typeof payload !== 'object' || Array.isArray(payload)) throw new Error('卡片数据必须是 JSON 对象。');
    const defaults = sampleFor(kind.value);
    for (const [key, example] of Object.entries(defaults)) {
      if (!Object.hasOwn(payload, key)) continue;
      const value = payload[key];
      if (typeof value !== typeof example || value === null || Array.isArray(value) !== Array.isArray(example)) {
        throw new Error(`字段 ${key} 的类型不正确。`);
      }
    }
    const next = { ...defaults, ...payload };
    if (!(next.renderScale > 0 && next.renderScale <= 4)) throw new Error('renderScale 必须大于 0，且不能超过 4。');
    cropRequest.value = null;
    delete files[kind.value];
    drafts[kind.value] = next;
    feedback.value = '已应用 JSON';
  } catch (error) {
    actionError.value = error.message;
  }
}

async function importJson(event) {
  const input = event.target;
  const file = input.files?.[0];
  const target = kind.value;
  input.value = '';
  if (!file) return;
  try {
    const value = await file.text();
    if (kind.value !== target) return;
    setMode('json');
    json.value = value.replace(/^\uFEFF/, '');
    useJson();
  } catch (error) {
    actionError.value = error.message;
  }
}

function save(blob, filename) {
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1500);
}

function fileName(extension) {
  const name = (data.value.name || kind.value).replace(/\[([^([\]]+)\([^)]*\)\]/g, '$1').replace(/[<>:"/\\|?*]/g, '_');
  return `${name.trim() || kind.value}.${extension}`;
}

function downloadJson() {
  save(new Blob([json.value], { type: 'application/json' }), fileName('json'));
}

async function copyJson() {
  actionError.value = '';
  feedback.value = '';
  try {
    await navigator.clipboard.writeText(json.value);
    feedback.value = '已复制 JSON';
  } catch {
    actionError.value = '无法写入剪贴板，请手动复制或下载。';
  }
}

async function downloadPng() {
  if (!renderer || exporting.value) return;
  exporting.value = true;
  actionError.value = '';
  feedback.value = '';
  try {
    const filename = fileName('png');
    const png = await renderer.render(kind.value, snapshot(), data.value.renderScale);
    save(png, filename);
    feedback.value = '已导出 PNG';
  } catch (error) {
    actionError.value = error.message;
  } finally {
    exporting.value = false;
  }
}

function setScale(event) {
  const scale = event.target.valueAsNumber;
  if (scale > 0 && scale <= 4) data.value.renderScale = scale;
  event.target.value = data.value.renderScale;
}
</script>

<template>
  <header class="topbar">
    <div class="topbar-inner">
      <a class="brand" href="#/yugioh" aria-label="返回游戏王卡片编辑">
        <span class="brand-glyph" aria-hidden="true"><i></i></span>
        <span>制卡工作台</span>
      </a>
      <nav class="template-nav" aria-label="卡片模板">
        <button v-for="template in templates" :key="template.id" type="button"
          :aria-current="kind === template.id ? 'page' : undefined" @click="navigate(template.id)">
          {{ template.short }}
        </button>
      </nav>
    </div>
  </header>

  <main class="workspace">
    <section class="workspace-heading">
      <h1>{{ selected.label }}</h1>
      <div class="heading-actions">
        <button class="button quiet" type="button" @click="restoreSample">恢复示例</button>
        <button class="button primary" type="button" :disabled="loading || !!renderError || exporting || !image" @click="downloadPng">
          <span aria-hidden="true">↓</span> {{ exporting ? '导出中…' : '导出 PNG' }}
        </button>
      </div>
    </section>

    <div class="workspace-grid">
      <section class="preview-panel panel" aria-label="卡片预览">
        <header class="panel-heading">
          <h2>卡片预览</h2>
          <button class="button compact" type="button" :disabled="!image" @click="dialog?.showModal()">放大预览</button>
        </header>
        <div class="preview-area" :class="['zoom-' + zoom, { 'is-loading': loading }]" :aria-busy="loading">
          <img v-if="image" :src="image" :alt="data.name ? '当前卡片预览' : selected.label" class="card-image">
          <div v-else class="preview-empty">
            <div class="ghost-card" aria-hidden="true"><span></span></div>
            <p role="status">{{ renderError ? '暂无预览' : '正在生成预览…' }}</p>
          </div>
        </div>
        <footer class="preview-footer">
          <div class="segmented" role="group" aria-label="预览缩放">
            <button type="button" :aria-pressed="zoom === 'fit'" @click="zoom = 'fit'">适合窗口</button>
            <button type="button" :aria-pressed="zoom === 'original'" @click="zoom = 'original'">原本尺寸</button>
          </div>
          <span role="status">{{ loading ? '渲染中…' : outputSize + ' px' }}</span>
        </footer>
        <p v-if="renderError" class="notice error" role="alert">{{ renderError }}</p>
      </section>

      <section class="editor-panel panel" aria-label="卡片设置">
        <header class="panel-heading">
          <h2>编辑卡片</h2>
          <div class="segmented" role="group" aria-label="编辑方式">
            <button type="button" :aria-pressed="mode === 'form'" @click="setMode('form')">表单</button>
            <button type="button" :aria-pressed="mode === 'json'" @click="setMode('json')">JSON</button>
          </div>
        </header>

        <div v-if="mode === 'form'" class="editor-content" :key="kind">
          <input ref="fileInput" type="file" accept="image/png,image/jpeg,image/webp,.png,.jpg,.jpeg,.webp" hidden
            @change="loadArtwork($event.target.files?.[0]); $event.target.value = ''">
          <details v-for="(section, index) in sections" :key="section.id" class="editor-group" :open="!section.collapsed">
            <summary>{{ section.title }}</summary>
            <div class="field-grid">
              <CardField v-for="field in section.fields" :key="field.key" :field="field"
                :model-value="data[field.key]" @update:model-value="applyField(field.key, $event)" />
            </div>
            <div v-if="index === 0 && canHaveArt" class="artwork" @dragover.prevent @drop.prevent="loadArtwork($event.dataTransfer.files?.[0])">
              <div class="artwork-heading">
                <label for="artwork-url" class="field-label">主图</label>
                <button class="button compact" type="button" @click="fileInput?.click()">选择图片</button>
              </div>
              <input id="artwork-url" type="text" :value="data.artwork?.startsWith('data:') ? '' : data.artwork"
                placeholder="粘贴图片网址，或把 PNG / JPEG / WebP 拖到这里" @change="setArtwork($event.target.value.trim())">
              <div v-if="data.artwork" class="artwork-current">
                <span>{{ files[kind] || (data.artwork.startsWith('data:') ? '已嵌入主图' : '已设置主图网址') }}</span>
                <button type="button" class="text-button" @click="setArtwork('')">移除主图</button>
              </div>
            </div>
          </details>
          <details class="editor-group" open>
            <summary>导出设置</summary>
            <div class="field-grid">
              <label class="field"><span class="field-label">输出倍率</span>
                <input type="number" min="0.01" max="4" step="0.01" :value="data.renderScale" @change="setScale">
              </label>
              <div class="field"><span class="field-label">图片尺寸</span><output class="output-size">{{ outputSize }} px</output></div>
            </div>
          </details>
        </div>

        <div v-else class="editor-content json-editor">
          <label class="field"><span class="field-label">卡片数据</span>
            <textarea v-model="json" rows="17" spellcheck="false" autocapitalize="off"></textarea>
          </label>
          <div class="json-actions">
            <input ref="jsonInput" type="file" accept="application/json,.json" hidden @change="importJson">
            <button class="button compact primary" type="button" @click="useJson">应用</button>
            <button class="button compact" type="button" @click="jsonInput?.click()">导入</button>
            <button class="button compact" type="button" @click="copyJson">复制</button>
            <button class="button compact" type="button" @click="downloadJson">下载 JSON</button>
          </div>
        </div>
        <p v-if="actionError" class="notice error" role="alert">{{ actionError }}</p>
        <p v-else-if="feedback" class="notice" role="status">{{ feedback }}</p>
      </section>
    </div>
  </main>

  <ArtworkCropDialog v-if="cropRequest" :file="cropRequest.file" :size="cropRequest.size"
    @cancel="cropRequest = null" @confirm="applyCrop" />
  <dialog ref="dialog" class="zoom-dialog" aria-label="放大预览" @click.self="dialog?.close()">
    <div class="zoom-content">
      <button type="button" class="button" @click="dialog?.close()">关闭</button>
      <img v-if="image" :src="image" alt="放大的卡片预览">
    </div>
  </dialog>
</template>

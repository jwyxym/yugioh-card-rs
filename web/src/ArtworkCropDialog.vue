<script setup>
import { onBeforeUnmount, onMounted, ref } from 'vue';
import Cropper from 'cropperjs';
import 'cropperjs/dist/cropper.css';

const props = defineProps({
  file: { type: File, required: true },
  size: { type: Array, required: true },
});
const emit = defineEmits(['cancel', 'confirm']);
const dialog = ref(null);
const image = ref(null);
const ready = ref(false);
const error = ref('');
const source = URL.createObjectURL(props.file);
const [maxWidth, maxHeight] = props.size;
let cropper;

onMounted(async () => {
  dialog.value.showModal();
  try {
    await image.value.decode();
    if (!image.value) return;
    cropper = new Cropper(image.value, {
      aspectRatio: maxWidth / maxHeight,
      viewMode: 1,
      dragMode: 'move',
      autoCropArea: 1,
      background: false,
      toggleDragModeOnDblclick: false,
      ready() { ready.value = true; },
    });
  } catch {
    error.value = '无法读取这张图片，请重新选择 PNG、JPEG 或 WebP。';
  }
});

onBeforeUnmount(() => {
  cropper?.destroy();
  URL.revokeObjectURL(source);
});

function finish() {
  if (!ready.value) return;
  try {
    const jpeg = props.file.type === 'image/jpeg' || /\.jpe?g$/i.test(props.file.name);
    const canvas = cropper.getCroppedCanvas({
      maxWidth,
      maxHeight,
      fillColor: jpeg ? '#fff' : 'transparent',
      imageSmoothingQuality: 'high',
    });
    if (!canvas?.width || !canvas.height) throw new Error();
    const artwork = canvas.toDataURL(jpeg ? 'image/jpeg' : 'image/png', 0.95);
    if (artwork === 'data:,') throw new Error();
    emit('confirm', artwork);
  } catch {
    error.value = '无法导出裁剪结果，请调整裁剪框后重试。';
  }
}
</script>

<template>
  <dialog ref="dialog" class="crop-dialog" aria-labelledby="crop-title" @close="emit('cancel')">
    <div class="crop-content">
      <header class="panel-heading">
        <h2 id="crop-title">裁剪主图</h2>
        <span>{{ file.name }}</span>
      </header>
      <div class="crop-stage">
        <img ref="image" :src="source" alt="待裁剪的主图">
      </div>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <footer class="crop-actions">
        <div class="crop-tools" aria-label="裁剪工具" role="group">
          <button class="button compact" type="button" :disabled="!ready" @click="cropper.zoom(0.1)">放大</button>
          <button class="button compact" type="button" :disabled="!ready" @click="cropper.zoom(-0.1)">缩小</button>
          <button class="button compact" type="button" :disabled="!ready" @click="cropper.reset()">重置</button>
        </div>
        <div class="crop-tools">
          <button class="button" type="button" @click="dialog.close()">取消</button>
          <button class="button primary" type="button" :disabled="!ready" @click="finish">应用裁剪</button>
        </div>
      </footer>
    </div>
  </dialog>
</template>

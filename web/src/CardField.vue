<script setup>
const props = defineProps({
  field: { type: Object, required: true },
  modelValue: { default: undefined },
});
const emit = defineEmits(['update:modelValue']);
const arrows = [
  [8, '↖', '左上'], [1, '↑', '上'], [2, '↗', '右上'],
  [7, '←', '左'], [0, '◆', '中心'], [3, '→', '右'],
  [6, '↙', '左下'], [5, '↓', '下'], [4, '↘', '右下'],
];

function update(event) {
  const input = event.target;
  const { type, min, max } = props.field;
  let value = input.value;
  if (type === 'checkbox') value = input.checked;
  if (type === 'number') {
    const numeric = input.valueAsNumber;
    if (!Number.isFinite(numeric)) {
      input.value = props.modelValue;
      return;
    }
    const rounded = props.field.step === 1 ? Math.round(numeric) : numeric;
    value = Math.min(max, Math.max(min, rounded));
    input.value = String(value);
  }
  if (type === 'list') {
    value = [...new Set(value.split(/[,，\s]+/).map(Number).filter((n) => Number.isSafeInteger(n) && n > 0))];
    input.value = value.join(', ');
  }
  emit('update:modelValue', value);
}

function toggleArrow(direction) {
  const selected = props.modelValue;
  emit('update:modelValue', selected.includes(direction)
    ? selected.filter((other) => other !== direction) : [...selected, direction].sort((a, b) => a - b));
}
</script>

<template>
  <div v-if="field.type === 'arrows'" class="field full" role="group" :aria-label="field.label">
    <span class="field-label">{{ field.label }}</span>
    <div class="link-grid">
      <template v-for="[direction, icon, label] in arrows" :key="direction">
        <button v-if="direction" type="button" :aria-label="label" :aria-pressed="modelValue.includes(direction)" @click="toggleArrow(direction)">{{ icon }}</button>
        <span v-else aria-hidden="true">{{ icon }}</span>
      </template>
    </div>
  </div>
  <div v-else-if="field.type === 'segments'" class="field full" role="group" :aria-label="field.label">
    <span class="field-label">{{ field.label }}</span>
    <div class="field-segments">
      <label v-for="[value, label] in field.options" :key="value">
        <input type="radio" :name="field.key" :value="value" :checked="modelValue === value" @change="update">
        <span>{{ label }}</span>
      </label>
    </div>
  </div>
  <label v-else-if="field.type === 'checkbox'" class="check-field">
    <input type="checkbox" :checked="modelValue" @change="update">
    <span>{{ field.label }}</span>
  </label>
  <label v-else class="field" :class="{ full: field.wide }">
    <span class="field-label">{{ field.label }}</span>
    <select v-if="field.type === 'select'" :value="modelValue" @change="update">
      <option v-for="[value, label] in field.options" :key="value" :value="value">{{ label }}</option>
    </select>
    <textarea v-else-if="field.type === 'textarea'" :value="modelValue" rows="3" @input="update"></textarea>
    <input v-else-if="field.type === 'number'" type="number" :value="modelValue" :min="field.min" :max="field.max" :step="field.step" @change="update">
    <input v-else-if="field.type === 'list'" type="text" :value="modelValue.join(', ')" :placeholder="field.placeholder" @change="update">
    <input v-else type="text" :value="modelValue" :placeholder="field.placeholder" @input="update">
  </label>
</template>

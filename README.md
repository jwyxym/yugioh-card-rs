# yugioh-card-rs

用 Rust 将游戏王卡片数据渲染成透明背景 PNG。原生 Rust、CLI、浏览器 WASM 共用同一套布局、字体和栅格化代码。JSON 使用上游卡片数据的 camelCase 字段名称，未提供的字段使用模板默认值。

| `--kind` | 模板 | 原始尺寸 |
| --- | --- | --- |
| `yugioh` | 游戏王现代卡面 | 1394 × 2031 |
| `rush-duel` | Rush Duel | 1394 × 2031 |
| `yugioh-back` | 游戏王卡背 | 1394 × 2031 |
| `field-center` | 决斗中心卡正反面 | 1488 × 2079 |
| `yugioh-series-2` | 游戏王第 2 期卡面 | 1394 × 2031 |

export const templates = [
  { id: 'yugioh', label: '游戏王卡片', short: '游戏王' },
  { id: 'rush-duel', label: '超速决斗', short: '超速决斗' },
  { id: 'yugioh-back', label: '游戏王卡背', short: '卡背' },
  { id: 'field-center', label: '场地中心卡', short: '场地中心' },
  { id: 'yugioh-series-2', label: '游戏王第 2 期卡', short: '第 2 期' },
];

// These are the artwork destinations in the Rust renderer's scene.
export function artworkSize(kind) {
  switch (kind) {
    case 'field-center': return [1308, 1907];
    case 'rush-duel': return [1254, 1258];
    case 'yugioh-series-2': return [990, 1100];
    default: return [1054, 1054];
  }
}

const blueEyes = {
  name: '青眼白龙',
  attribute: 'light',
  level: 8,
  monsterTypeLine: '龙族／通常',
  atk: 3000,
  def: 2500,
  cardText: '以高攻击力著称的传说之龙。任何对手都能将之粉碎，其破坏力不可估量。',
};

const common = { renderScale: 1, roundCorners: true };
const front = {
  artwork: '', name: '', nameColor: '', language: 'sc', cardLayout: 'monster', monsterFrame: 'normal',
  attribute: 'dark', level: 0, spellTrapIcon: '', atk: 0, def: 0, monsterTypeLine: '',
  cardText: '', cardTextAlign: 'justify', cardNumber: '', cornerMark: '',
  compressCardTextSegments: [], bodyTextFontSizeScale: 1, bodyTextLineHeightScale: 1, bodyTextLetterSpacing: 0, bodyTextOffsetX: 0, bodyTextOffsetY: 0, bodyTextStrokeWidth: 0,
};
const typography = {
  textStylePreset: '', nameTextAlign: 'left', applyNameGradient: false,
  nameGradientColor1: '#999999', nameGradientColor2: '#ffffff', password: '', copyrightLanguage: '',
};

export function sampleFor(kind) {
  const defaults = {
    yugioh: {
      ...front, ...typography, ...blueEyes, cardNumber: 'SD25-SC001', password: '89631139',
      pendulumFrame: 'normal-pendulum', rank: 0, pendulumScale: 0, pendulumEffect: '',
      showBattleStats: true, linkArrows: [], rarity: '', show20thAnniversaryMark: false,
    },
    'rush-duel': { ...front, ...blueEyes, cardNumber: 'RD/KP01-SC000', maximumAtk: 0, rarity: '', showLegendMark: true },
    'yugioh-back': { backDesign: 'normal', gameLogo: 'ocg', showKonamiLogo: true, showRegisteredMark: true },
    'field-center': { renderBackSide: false, artwork: '' },
    'yugioh-series-2': {
      ...front, ...typography, ...blueEyes, language: 'jp', name: '[青眼の白龍(ブルーアイズ・ホワイト・ドラゴン)]',
      monsterTypeLine: 'ドラゴン[族(ぞく)]', cardText: '高い[攻撃力(こうげきりょく)]を[誇(ほこ)]る[伝説(でんせつ)]のドラゴン。',
      cardNumber: 'LB-01', copyrightLanguage: 'jp',
    },
  };
  return structuredClone({ ...common, ...defaults[kind] });
}

const pairs = (values) => Object.entries(values);
const layouts = pairs({ monster: '怪兽卡', spell: '魔法卡', trap: '陷阱卡', pendulum: '灵摆怪兽' });
const frames = pairs({
  normal: '通常怪兽', effect: '效果怪兽', ritual: '仪式怪兽', fusion: '融合怪兽', synchro: '同调怪兽',
  xyz: '超量怪兽', link: '连接怪兽', token: '衍生物', tormentor: '欧贝利斯克', 'sky-dragon': '奥西里斯', 'winged-dragon': '太阳神',
});
const languages = pairs({ sc: '简体中文', tc: '繁体中文', jp: '日语', kr: '韩语', en: '英语', astral: '星光文字' });
const attributes = pairs({ dark: '暗', light: '光', earth: '地', water: '水', fire: '炎', wind: '风', divine: '神', '': '无' });
const spellIcons = pairs({ '': '无', equip: '装备', field: '场地', 'quick-play': '速攻', ritual: '仪式', continuous: '永续', counter: '反击' });
const alignments = pairs({ left: '左对齐', center: '居中', right: '右对齐', justify: '两端对齐' });
const rarities = pairs({ '': '无', dt: 'DT', ur: 'UR', gr: 'GR', hr: 'HR', ser: 'SER', gser: 'GSER', pser: 'PSER', sr: 'SR', rr: 'RR' });
const corners = pairs({ '': '无', laser1: '镭射 1', laser2: '镭射 2', laser3: '镭射 3', laser4: '镭射 4' });
const select = (key, label, options) => ({ key, label, type: 'select', options });
const segments = (key, label, options) => ({ key, label, type: 'segments', options, wide: true });
const number = (key, label, min, max, step = 1) => ({ key, label, type: 'number', min, max, step });
const toggle = (key, label) => ({ key, label, type: 'checkbox' });
const text = (key, label, wide = false, placeholder = '') => ({ key, label, wide, placeholder, type: 'text' });
const multiline = (key, label) => ({ key, label, type: 'textarea', wide: true });
const only = (options, ...keys) => options.filter(([value]) => keys.includes(value));

export function cardSections(kind, data) {
  const modern = kind === 'yugioh';
  const rush = kind === 'rush-duel';
  const series2 = kind === 'yugioh-series-2';
  if (kind === 'yugioh-back') {
    return [{ id: 'basic', title: '卡背设置', fields: [
      select('backDesign', '卡背款式', pairs({ normal: '标准', tormentor: '欧贝利斯克', 'sky-dragon': '奥西里斯', 'winged-dragon': '太阳神' })),
      select('gameLogo', '游戏标志', pairs({ ocg: 'OCG', tcg: 'TCG', rd: 'Rush Duel', '': '隐藏' })),
      toggle('showKonamiLogo', '显示 KONAMI 标志'), toggle('showRegisteredMark', '显示注册商标'),
      toggle('roundCorners', '圆角'),
    ] }];
  }
  if (kind === 'field-center') {
    return [{ id: 'basic', title: '场地中心卡', fields: [
      toggle('renderBackSide', '显示背面'), toggle('roundCorners', '圆角'),
    ] }];
  }

  const pendulum = data.cardLayout === 'pendulum';
  const isMonster = data.cardLayout === 'monster' || pendulum;
  const xyz = pendulum ? data.pendulumFrame === 'xyz-pendulum' : data.monsterFrame === 'xyz';
  const link = modern && !pendulum && data.monsterFrame === 'link';
  const validFrames = modern ? frames.slice(0, 8) : series2
    ? only(frames, 'normal', 'effect', 'ritual', 'fusion', 'tormentor', 'sky-dragon', 'winged-dragon') : frames.slice(0, 4);
  const base = [
    text('name', '卡名', true, '输入卡片名称'),
    select('language', '语言', modern ? languages : series2 ? only(languages, 'jp') : only(languages, 'sc', 'jp')),
    segments('cardLayout', '卡片类型', modern ? layouts : layouts.slice(0, 3)),
  ];
  const details = [];
  if (isMonster) {
    base.push(pendulum
      ? select('pendulumFrame', '灵摆卡框', frames.slice(0, 6).map(([value, label]) => [`${value}-pendulum`, label]))
      : select('monsterFrame', '怪兽卡框', validFrames));
    base.push(segments('attribute', '属性', attributes));
    if (!link) base.push(xyz ? number('rank', '阶级', 0, 13) : number('level', '等级', 0, series2 ? 12 : 13));
    if (pendulum) base.push(number('pendulumScale', '灵摆刻度', 0, 13));
    if (link) base.push({ key: 'linkArrows', label: '连接标记', type: 'arrows', wide: true });
    details.push(text('monsterTypeLine', '种族／分类', true, '例如 龙族／效果'));
    if (modern) details.push(toggle('showBattleStats', '显示攻击力和守备力'));
    if (!modern || data.showBattleStats) {
      details.push(number('atk', '攻击力', -2, 2147483647));
      if (!link) details.push(number('def', '守备力', -2, 2147483647));
    }
    if (rush) details.push(number('maximumAtk', '极限攻击力', 0, 2147483647));
    if (pendulum) details.push(multiline('pendulumEffect', '灵摆效果'));
  } else {
    base.push(select('spellTrapIcon', '魔法／陷阱图标', spellIcons));
  }
  details.push(multiline('cardText', '卡片效果／描述'));

  const style = [
    text('nameColor', '卡名颜色', false, '自动，例如 #ffffff'),
    select('cardTextAlign', '正文对齐', alignments),
    number('bodyTextLineHeightScale', '正文行距倍率', 0.5, 3, 0.05),
    number('bodyTextLetterSpacing', '正文字间距', -10, 20, 0.5),
    number('bodyTextOffsetX', '正文水平偏移', -200, 200),
    number('bodyTextOffsetY', '正文垂直偏移', -200, 200),
    number('bodyTextFontSizeScale', '正文大小倍率', 0.05, 8, 0.05),
    number('bodyTextStrokeWidth', '描边宽度', 0, 40, 0.1),
    { key: 'compressCardTextSegments', label: '单行压缩段落', type: 'list', placeholder: '例如 1, 3', wide: true },
  ];
  if (!rush) {
    style.push(
      select('textStylePreset', '文字样式', pairs({ '': '语言默认', custom1: '自定义 1', custom2: '自定义 2' })),
      segments('nameTextAlign', '卡名对齐', alignments.slice(0, 3)),
      toggle('applyNameGradient', '卡名渐变'),
    );
    if (data.applyNameGradient) style.push(text('nameGradientColor1', '渐变起色'), text('nameGradientColor2', '渐变止色'));
  }
  const marks = [text('cardNumber', '卡片编号'), select('cornerMark', '防伪角标', corners)];
  if (!rush) {
    marks.push(text('password', '卡片密码'));
    marks.push(select('copyrightLanguage', '版权文字', pairs(series2 ? { '': '无', jp: '日文' } : { '': '无', sc: '简中', jp: '日文', en: '英文' })));
  }
  if (modern) {
    marks.push(select('rarity', '稀有度', rarities.slice(0, 8)), toggle('show20thAnniversaryMark', '20 周年标记'));
  }
  if (rush) {
    marks.push(select('rarity', '稀有度', only(rarities, '', 'sr', 'rr', 'pser')), toggle('showLegendMark', '显示 LEGEND 标记'));
  }
  marks.push(toggle('roundCorners', '圆角'));
  return [
    { id: 'basic', title: '基本信息', fields: base },
    { id: 'text', title: '数值与效果', fields: details },
    { id: 'style', title: '文字排版', fields: style },
    { id: 'marks', title: '编号与工艺', fields: marks },
  ];
}

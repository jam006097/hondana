export type Layers = Record<string, readonly string[]>;

export const CRATES: Layers = {
  domain: [],
  testkit: ['domain'],
  application: ['domain'],
  adapters: ['domain', 'application'],
  web: ['domain', 'application', 'adapters'],
  desktop: ['domain', 'adapters'],
};

const SHARED = 'store-scripts/shared';
const KINDLE = 'store-scripts/stores/kindle';
const KOBO = 'store-scripts/stores/kobo';
const HONTO = 'store-scripts/stores/honto';

export const FOLDERS: Layers = {
  '.': [],
  scripts: [],
  [SHARED]: [],
  [KINDLE]: [SHARED],
  [KOBO]: [SHARED],
  [HONTO]: [SHARED],
  'store-scripts/entry': [SHARED, KINDLE, KOBO, HONTO],
  e2e: [SHARED],
};

const DOMAIN: Layers = {
  error: [],
  text: [],
  values: ['error'],
  decoration: ['text'],
  numeral: ['text'],
  volume: ['text', 'numeral'],
  series: ['text', 'decoration', 'numeral', 'values', 'volume'],
  holding: ['error', 'values', 'decoration'],
  shelf: ['text', 'values', 'volume', 'series', 'holding'],
  book_name: ['text', 'values', 'decoration', 'volume', 'series'],
  hand: ['text', 'values', 'holding', 'shelf'],
  grouping: ['text', 'values', 'volume', 'holding', 'shelf', 'hand'],
  library: ['values', 'holding', 'shelf', 'book_name'],
};

const ADAPTERS: Layers = {
  store_code: [],
  reading_place: [],
  login_news: ['store_code'],
  import: ['store_code', 'reading_place'],
  storage: ['store_code', 'reading_place', 'import'],
  hand_storage: ['store_code'],
  presenter: ['store_code', 'login_news'],
  desktop: ['store_code', 'login_news', 'import', 'presenter'],
};

const WINDOWS = ['windows', 'login'];
const DESKTOP: Layers = {
  checking: [],
  windows: ['checking'],
  updates: ['checking'],
  menu: ['windows'],
  login: ['windows'],
  store_pages: WINDOWS,
  shelf_reading: [...WINDOWS, 'store_pages'],
  book_opening: [...WINDOWS, 'store_pages'],
  live_check: [...WINDOWS, 'checking', 'store_pages'],
};

const STATE = 'app/state';
const HELP = 'app/help';
const WEB: Layers = {
  desktop_bridge: [],
  device_storage: [],
  [STATE]: ['desktop_bridge', 'device_storage'],
  [HELP]: [STATE],
  'app/banners': [STATE],
  'app/cards': [STATE],
  'app/choices': [STATE],
  'app/import_panel': [STATE, HELP],
  'app/hand': [STATE],
  'app/series': [STATE, 'app/cards', 'app/hand'],
  'app/keys': ['app/series'],
  'app/toolbar': [STATE, HELP, 'app/choices', 'app/hand'],
  'app/updates': [STATE, HELP, 'desktop_bridge'],
  'app/settings': [STATE, HELP, 'app/hand', 'app/updates', 'device_storage'],
  'app/shelf_panel': [
    STATE,
    HELP,
    'app/cards',
    'app/choices',
    'app/keys',
    'app/series',
    'app/toolbar',
  ],
  app: [
    STATE,
    HELP,
    'app/banners',
    'app/import_panel',
    'app/settings',
    'app/shelf_panel',
    'app/updates',
  ],
};

const USE_CASES = [
  'LibraryRepository',
  'RepositoryError',
  'RefreshStep',
  'StoreRead',
  'StoreReply',
  'change_hand',
  'clear_shelf',
  'forget_hand',
  'has_hand_changes',
  'plan_refresh',
  'read_store_list',
  'record_opening',
  'refresh_store',
  'view_groups_with_hand',
  'view_shelf',
];

export const WEB_MAY_USE: Record<string, readonly string[]> = {
  '*': USE_CASES,
  device_storage: ['HandRepository', 'LibraryRepository', 'RepositoryError'],
};

export const MODULES: Record<string, Layers> = {
  domain: DOMAIN,
  application: {
    repository: [],
    shelf: ['repository'],
    refresh: ['repository', 'shelf'],
    hand: ['repository', 'shelf'],
  },
  testkit: {},
  adapters: ADAPTERS,
  desktop: DESKTOP,
  web: WEB,
};

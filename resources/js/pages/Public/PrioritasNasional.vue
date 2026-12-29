<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Home,
    ChevronRight,
    Flag,
    TrendingUp,
    Map as MapIcon,
    Users,
    Heart,
    Route,
    Leaf,
    ShieldCheck,
    Scale,
    Landmark,
    Search,
    X,
    ArrowRight,
    Compass,
    BarChart3,
    RotateCcw,
} from 'lucide-vue-next';

interface NationalPriorityItem {
    id: string;
    code: string;
    title: string;
    description: string;
    realization_percent: number;
    target_percent: number;
    status_indicator: 'positive' | 'stagnant' | 'negative' | string;
    icon_key: string;
    period_label: string;
    regional_alignment: string | null;
    sort_order: number;
}

interface GisDistrictItem {
    id: string;
    name: string;
    population: number;
    area_km2: number;
    villages_count: number;
    poverty_rate: number;
    road_good_percent: number;
    stunting_rate: number;
    featured_potential: string;
    data_year: number;
}

interface Props {
    items: NationalPriorityItem[];
    districts: GisDistrictItem[];
}

const props = defineProps<Props>();

const searchQuery = ref('');
const statusFilter = ref<'all' | 'positive' | 'stagnant' | 'negative'>('all');
const selectedItem = ref<NationalPriorityItem | null>(null);
const selectedDistrict = ref<GisDistrictItem | null>(props.districts[0] ?? null);

onMounted(() => {
    if (typeof window === 'undefined') return;
    const itemId = new URLSearchParams(window.location.search).get('item')?.trim();
    if (itemId) {
        const found = props.items.find((i) => i.id === itemId);
        if (found) {
            selectedItem.value = found;
        }
    }
});

const avgRealization = computed(() => {
    if (props.items.length === 0) return 0;
    const sum = props.items.reduce((acc, i) => acc + i.realization_percent, 0);
    return Math.round(sum / props.items.length);
});

const activePeriod = computed(() => props.items[0]?.period_label || 'RPJMN 2025–2029');

const filteredItems = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.items.filter((item) => {
        const matchStatus = statusFilter.value === 'all' || item.status_indicator === statusFilter.value;
        const matchQ =
            !q ||
            item.title.toLowerCase().includes(q) ||
            item.code.toLowerCase().includes(q) ||
            item.description.toLowerCase().includes(q);
        return matchStatus && matchQ;
    });
});

const resolveIcon = (key: string) => {
    switch (key) {
        case 'map':
            return MapIcon;
        case 'users':
            return Users;
        case 'heart':
            return Heart;
        case 'road':
            return Route;
        case 'leaf':
            return Leaf;
        case 'shield':
            return ShieldCheck;
        case 'scale':
            return Scale;
        case 'landmark':
            return Landmark;
        default:
            return TrendingUp;
    }
};

// Hitung status indikator capaian PPN per kecamatan berdasarkan data GIS MariaDB
const getDistrictStatus = (d: GisDistrictItem): 'positive' | 'stagnant' | 'negative' => {
    // Positif jika jalan mantap >= 83% dan kemiskinan < 9.5%
    if (d.road_good_percent >= 83 && d.poverty_rate < 9.5) return 'positive';
    // Perlu percepatan jika kemiskinan >= 10.5% atau jalan mantap < 78%
    if (d.poverty_rate >= 10.5 || d.road_good_percent < 78) return 'negative';
    return 'stagnant';
};

const getDistrictColor = (d?: GisDistrictItem): string => {
    if (!d) return '#94a3b8';
    const st = getDistrictStatus(d);
    if (st === 'positive') return '#006c3a';
    if (st === 'stagnant') return '#f59e0b';
    return '#dc2626';
};

const normalizeDistrictKey = (name?: string | null) =>
    (name ?? '').toLowerCase().replace(/\s+/g, '').trim();

const districtByName = computed(() => {
    const m = new Map<string, GisDistrictItem>();
    for (const d of props.districts) {
        m.set(normalizeDistrictKey(d.name), d);
    }
    return m;
});

// --- LIVE LEAFLET GIS MAP ---
const mapEl = ref<HTMLDivElement | null>(null);
const mapLoading = ref(true);
let map: L.Map | null = null;
let borderLayer: L.GeoJSON | null = null;

const resetMap = () => {
    if (!map) return;
    if (borderLayer) {
        map.fitBounds(borderLayer.getBounds(), { padding: [16, 16] });
    } else {
        map.setView([-5.358, 104.975], 11);
    }
};

onMounted(async () => {
    if (!mapEl.value) return;

    map = L.map(mapEl.value, {
        center: [-5.358, 104.975],
        zoom: 11,
        scrollWheelZoom: false,
    });

    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '&copy; OpenStreetMap contributors',
        maxZoom: 18,
        className: 'osm-clean-tiles',
    }).addTo(map);

    try {
        const [kecRes, kabRes] = await Promise.all([
            fetch('/geojson/kecamatan.geojson'),
            fetch('/geojson/kabupaten.geojson'),
        ]);

        if (kecRes.ok) {
            const kecData = await kecRes.json();
            const kecLayer = L.geoJSON(kecData, {
                style: (feature) => {
                    const nm = (feature?.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan || '';
                    const d = districtByName.value.get(normalizeDistrictKey(nm));
                    return {
                        fillColor: getDistrictColor(d),
                        weight: 1.5,
                        color: '#ffffff',
                        fillOpacity: 0.72,
                    };
                },
                onEachFeature: (feature, layer) => {
                    const nm = (feature.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan || '';
                    const d = districtByName.value.get(normalizeDistrictKey(nm));
                    if (nm) {
                        const statusLabel = d
                            ? getDistrictStatus(d) === 'positive'
                                ? 'Indikator Positif'
                                : getDistrictStatus(d) === 'stagnant'
                                  ? 'Indikator Stagnan'
                                  : 'Perlu Percepatan'
                            : '';
                        layer.bindTooltip(`Kec. ${nm}${statusLabel ? ` • ${statusLabel}` : ''}`, {
                            sticky: true,
                            className: 'bapperida-pn-tooltip',
                        });
                    }
                    layer.on({
                        mouseover: (e) => {
                            (e.target as L.Path).setStyle({ weight: 3, color: '#024425', fillOpacity: 0.9 });
                        },
                        mouseout: (e) => {
                            kecLayer.resetStyle(e.target);
                        },
                        click: (e) => {
                            if (d) selectedDistrict.value = d;
                            if (map && 'getBounds' in e.target) {
                                map.fitBounds(e.target.getBounds(), { padding: [30, 30], maxZoom: 13 });
                            }
                        },
                    });
                },
            }).addTo(map);
        }

        if (kabRes.ok) {
            const kabData = await kabRes.json();
            borderLayer = L.geoJSON(kabData, {
                style: { color: '#0f172a', weight: 2.2, fillOpacity: 0, dashArray: '4 3' },
                interactive: false,
            }).addTo(map);
            map.fitBounds(borderLayer.getBounds(), { padding: [16, 16] });
        }
    } catch {
        // ignore network errors
    } finally {
        mapLoading.value = false;
    }
});

onUnmounted(() => {
    if (map) {
        map.remove();
        map = null;
    }
});
</script>

<template>
    <Head>
        <title>Prioritas Nasional - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Penyelarasan 9 Prioritas Pembangunan Nasional (PPN) dan peta spasial capaian indikator nasional di Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Prioritas Nasional">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">
                        Prioritas Nasional
                    </span>
                </nav>
            </div>
        </div>

        <!-- Editorial Header -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-12">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2 max-w-3xl">
                    <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                        <Flag class="w-3.5 h-3.5" />
                        <span>Sinkronisasi {{ activePeriod }}</span>
                    </span>
                    <h1 class="text-2xl sm:text-3xl lg:text-4xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Prioritas Pembangunan Nasional di Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Pemantauan realisasi 9 Prioritas Pembangunan Nasional (PPN) beserta peta spasial capaian indikator wilayah di 9 kecamatan Kabupaten Pringsewu.
                    </p>
                </div>

                <!-- Summary Stat -->
                <div class="bg-white/95 rounded-md border border-emerald-200/80 px-5 py-3.5 shadow-2xs flex items-center gap-4 shrink-0">
                    <div>
                        <span class="block text-[10px] font-bold uppercase tracking-wider text-slate-400">
                            Rata-Rata Realisasi PPN
                        </span>
                        <span class="block text-2xl font-extrabold text-[#024425] tabular-nums">
                            {{ avgRealization }}%
                        </span>
                    </div>
                    <div class="h-10 w-[1px] bg-slate-200" />
                    <div class="text-xs text-slate-600">
                        <strong class="block text-[#006c3a]">{{ items.length }} Prioritas</strong>
                        <span>Tersinkronisasi</span>
                    </div>
                </div>
            </div>
        </section>

        <!-- MAIN WORKSPACE -->
        <div class="bg-[#F8FAFC] py-10 sm:py-12">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 grid grid-cols-1 lg:grid-cols-12 gap-7 items-start">
                <!-- LEFT SIDEBAR (3 cols) -->
                <aside class="lg:col-span-3 space-y-4 lg:sticky lg:top-24">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 space-y-3">
                        <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Cari &amp; Filter Indikator
                        </h2>
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Cari prioritas nasional..."
                                class="w-full pl-9 pr-7 py-2 rounded-sm border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                            <button
                                v-if="searchQuery"
                                type="button"
                                class="absolute right-2 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-700 cursor-pointer"
                                @click="searchQuery = ''"
                            >
                                <X class="w-3.5 h-3.5" />
                            </button>
                        </div>

                        <div class="space-y-1 pt-1">
                            <button
                                v-for="st in [
                                    { id: 'all', label: 'Semua Indikator' },
                                    { id: 'positive', label: 'Indikator Positif' },
                                    { id: 'stagnant', label: 'Indikator Stagnan' },
                                    { id: 'negative', label: 'Perlu Percepatan' },
                                ]"
                                :key="st.id"
                                type="button"
                                :class="[
                                    statusFilter === st.id
                                        ? 'bg-[#024425] text-white font-bold'
                                        : 'bg-slate-50 text-slate-700 hover:bg-emerald-50 hover:text-[#024425] font-medium',
                                    'w-full px-3 py-2 rounded-xs text-xs text-left transition-colors cursor-pointer',
                                ]"
                                @click="statusFilter = st.id as any"
                            >
                                {{ st.label }}
                            </button>
                        </div>
                    </div>

                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 space-y-2.5">
                        <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Tautan Terkait
                        </h2>
                        <div class="flex flex-col gap-1.5 text-xs">
                            <a href="#peta-ppn-section" class="inline-flex items-center justify-between px-3 py-2 rounded-xs bg-emerald-50 text-[#024425] font-bold hover:bg-emerald-100 transition-colors">
                                <span>Peta Capaian GIS</span>
                                <MapIcon class="w-3.5 h-3.5 text-[#006c3a]" />
                            </a>
                            <Link href="/prioritas-daerah" class="inline-flex items-center justify-between px-3 py-2 rounded-xs bg-slate-50 text-slate-700 hover:bg-emerald-50 hover:text-[#024425] font-semibold transition-colors">
                                <span>Prioritas Daerah</span>
                                <Compass class="w-3.5 h-3.5 text-[#006c3a]" />
                            </Link>
                            <Link href="/capaian-pembangunan" class="inline-flex items-center justify-between px-3 py-2 rounded-xs bg-slate-50 text-slate-700 hover:bg-emerald-50 hover:text-[#024425] font-semibold transition-colors">
                                <span>Capaian Pembangunan</span>
                                <BarChart3 class="w-3.5 h-3.5 text-[#006c3a]" />
                            </Link>
                            <Link href="/gis" class="inline-flex items-center justify-between px-3 py-2 rounded-xs bg-slate-50 text-slate-700 hover:bg-emerald-50 hover:text-[#024425] font-semibold transition-colors">
                                <span>Portal WebGIS Penuh</span>
                                <ArrowRight class="w-3.5 h-3.5 text-[#006c3a]" />
                            </Link>
                        </div>
                    </div>
                </aside>

                <!-- RIGHT MAIN CONTENT (9 cols) -->
                <div class="lg:col-span-9 space-y-8">
                    <!-- 9 CARDS GRID -->
                    <section class="space-y-4">
                        <div class="flex items-center justify-between border-b border-slate-200 pb-3">
                            <h2 class="text-base sm:text-lg font-extrabold text-[#024425]">
                                Daftar Prioritas Pembangunan Nasional ({{ filteredItems.length }})
                            </h2>
                            <span class="text-[11px] font-semibold text-slate-400">
                                Klik kartu untuk detail penyelarasan
                            </span>
                        </div>

                        <div v-if="filteredItems.length === 0" class="bg-white rounded-md border border-slate-200 p-10 text-center text-xs text-slate-500">
                            Tidak ada indikator Prioritas Nasional yang sesuai filter.
                        </div>

                        <div v-else class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-4">
                            <article
                                v-for="item in filteredItems"
                                :key="item.id"
                                class="bg-white rounded-md border border-slate-200/90 hover:border-[#006c3a]/60 shadow-2xs hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 p-5 flex flex-col justify-between gap-4 cursor-pointer group"
                                @click="selectedItem = item"
                            >
                                <div class="space-y-3">
                                    <div class="flex items-start justify-between gap-2">
                                        <div class="w-9 h-9 rounded-sm bg-[#024425] group-hover:bg-[#006c3a] text-white flex items-center justify-center shrink-0 transition-colors">
                                            <component :is="resolveIcon(item.icon_key)" class="w-4 h-4 text-emerald-300" />
                                        </div>
                                        <span
                                            :class="[
                                                item.status_indicator === 'positive'
                                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                    : item.status_indicator === 'stagnant'
                                                      ? 'bg-amber-50 text-amber-800 border-amber-200'
                                                      : 'bg-rose-50 text-rose-700 border-rose-200',
                                                'px-2 py-0.5 rounded-xs border text-[10px] font-extrabold uppercase',
                                            ]"
                                        >
                                            {{
                                                item.status_indicator === 'positive'
                                                    ? 'Positif'
                                                    : item.status_indicator === 'stagnant'
                                                      ? 'Stagnan'
                                                      : 'Perlu Percepatan'
                                            }}
                                        </span>
                                    </div>

                                    <div>
                                        <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                            {{ item.code }}
                                        </span>
                                        <h3 class="text-sm font-extrabold text-slate-900 group-hover:text-[#024425] leading-snug mt-0.5">
                                            {{ item.title }}
                                        </h3>
                                    </div>
                                </div>

                                <div class="space-y-2 pt-2 border-t border-slate-100">
                                    <div class="flex items-baseline justify-between">
                                        <span class="text-2xl font-extrabold text-[#024425] tabular-nums">
                                            {{ item.realization_percent }}%
                                        </span>
                                        <span class="text-[11px] font-bold text-slate-500 tabular-nums">
                                            Target: {{ item.target_percent }}%
                                        </span>
                                    </div>
                                    <div class="w-full h-2 rounded-full bg-slate-100 overflow-hidden">
                                        <div
                                            :style="{ width: `${Math.min(100, Math.max(4, item.realization_percent))}%` }"
                                            :class="[
                                                item.status_indicator === 'negative'
                                                    ? 'bg-rose-600'
                                                    : item.status_indicator === 'stagnant'
                                                      ? 'bg-amber-500'
                                                      : 'bg-gradient-to-r from-[#024425] to-[#006c3a]',
                                                'h-full rounded-full transition-all duration-500',
                                            ]"
                                        />
                                    </div>
                                </div>
                            </article>
                        </div>
                    </section>

                    <!-- LIVE INTERACTIVE GIS MAP SECTION -->
                    <section id="peta-ppn-section" class="bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden scroll-mt-24">
                        <div class="p-5 border-b border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                            <div>
                                <span class="text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                    Integrasi WebGIS Kabupaten Pringsewu
                                </span>
                                <h2 class="text-base sm:text-lg font-extrabold text-[#024425]">
                                    Peta Capaian Prioritas Nasional per Kecamatan
                                </h2>
                            </div>

                            <div class="flex flex-wrap items-center gap-2">
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm border border-slate-200 bg-slate-50 hover:bg-emerald-50 text-xs font-bold text-[#024425] cursor-pointer"
                                    @click="resetMap"
                                >
                                    <RotateCcw class="w-3.5 h-3.5 text-[#006c3a]" />
                                    <span>Reset Peta</span>
                                </button>
                                <Link
                                    href="/gis"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold"
                                >
                                    <span>Buka WebGIS Penuh</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </Link>
                            </div>
                        </div>

                        <!-- Legend Bar -->
                        <div class="px-5 py-2.5 bg-slate-50 border-b border-slate-100 flex flex-wrap items-center gap-x-5 gap-y-1.5 text-xs font-semibold text-slate-700">
                            <span class="inline-flex items-center gap-1.5">
                                <span class="w-3 h-3 rounded-full bg-[#006c3a]" />
                                <span>Indikator Positif</span>
                            </span>
                            <span class="inline-flex items-center gap-1.5">
                                <span class="w-3 h-3 rounded-full bg-amber-500" />
                                <span>Indikator Stagnan</span>
                            </span>
                            <span class="inline-flex items-center gap-1.5">
                                <span class="w-3 h-3 rounded-full bg-red-600" />
                                <span>Perlu Percepatan</span>
                            </span>
                        </div>

                        <!-- Map + District Summary Split -->
                        <div class="grid grid-cols-1 md:grid-cols-12">
                            <div class="md:col-span-8 relative h-[360px] sm:h-[400px] bg-slate-100">
                                <div ref="mapEl" class="w-full h-full z-10" />
                                <div
                                    v-if="mapLoading"
                                    class="absolute inset-0 z-20 bg-white/80 flex items-center justify-center text-xs font-bold text-[#024425]"
                                >
                                    Memuat Peta GeoJSON Kabupaten Pringsewu...
                                </div>
                            </div>

                            <div class="md:col-span-4 p-5 border-t md:border-t-0 md:border-l border-slate-100 bg-slate-50/50 flex flex-col justify-between gap-4">
                                <div v-if="selectedDistrict" class="space-y-3">
                                    <div>
                                        <span class="text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                            Wilayah Kecamatan Terpilih
                                        </span>
                                        <h3 class="text-lg font-extrabold text-[#024425]">
                                            Kec. {{ selectedDistrict.name }}
                                        </h3>
                                    </div>

                                    <div class="space-y-2 text-xs">
                                        <div class="flex justify-between py-1.5 border-b border-slate-200/70">
                                            <span class="text-slate-500">Jalan Mantap</span>
                                            <strong class="text-[#024425] tabular-nums">{{ selectedDistrict.road_good_percent }}%</strong>
                                        </div>
                                        <div class="flex justify-between py-1.5 border-b border-slate-200/70">
                                            <span class="text-slate-500">Tingkat Kemiskinan</span>
                                            <strong class="text-amber-700 tabular-nums">{{ selectedDistrict.poverty_rate }}%</strong>
                                        </div>
                                        <div class="flex justify-between py-1.5 border-b border-slate-200/70">
                                            <span class="text-slate-500">Prevalensi Stunting</span>
                                            <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.stunting_rate }}%</strong>
                                        </div>
                                        <div class="flex justify-between py-1.5">
                                            <span class="text-slate-500">Jumlah Pekon / Kel</span>
                                            <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.villages_count }}</strong>
                                        </div>
                                    </div>

                                    <p class="text-[11px] text-slate-600 leading-relaxed bg-white p-3 rounded-sm border border-slate-200/80">
                                        <strong class="block text-[#024425] mb-0.5">Fokus Potensi:</strong>
                                        {{ selectedDistrict.featured_potential }}
                                    </p>
                                </div>

                                <p class="text-[10px] text-slate-400">
                                    Klik poligon kecamatan mana saja di peta untuk melihat kontribusi indikator wilayah.
                                </p>
                            </div>
                        </div>
                    </section>
                </div>
            </div>
        </div>

        <!-- MODAL DETAIL PRIORITAS NASIONAL (HEADER TAPIS GAJAH PRINGSEWU) -->
        <Teleport to="body">
            <div
                v-if="selectedItem"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-4"
                @click.self="selectedItem = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-2xl overflow-hidden">
                    <div class="relative px-6 py-6 min-h-[112px] bg-[#024425] text-white overflow-hidden flex items-center">
                        <div
                            class="absolute inset-0 bg-cover bg-no-repeat opacity-55 pointer-events-none"
                            style="background-image: url('/images/backgrounds/modal_header_tapis_gajah.jpg'); background-position: center 38%;"
                            aria-hidden="true"
                        />
                        <div
                            class="absolute inset-0 bg-gradient-to-r from-[#024425]/80 via-[#024425]/45 to-[#024425]/25 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="relative z-10 w-full flex items-start justify-between gap-4">
                            <div class="space-y-1">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/15 border border-white/15 text-[10px] font-extrabold uppercase tracking-wider text-emerald-200">
                                    {{ selectedItem.code }} • {{ selectedItem.period_label }}
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold leading-snug">
                                    {{ selectedItem.title }}
                                </h3>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-sm bg-black/25 hover:bg-black/45 border border-white/15 text-white cursor-pointer shrink-0"
                                @click="selectedItem = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-6 space-y-4">
                        <p class="text-xs sm:text-sm text-slate-700 leading-[1.85] text-justify">
                            {{ selectedItem.description }}
                        </p>

                        <div class="grid grid-cols-2 gap-3">
                            <div class="p-3.5 rounded-sm bg-emerald-50/75 border border-emerald-200/80">
                                <span class="block text-[10px] font-extrabold uppercase text-[#006c3a]">Realisasi Saat Ini</span>
                                <span class="block text-xl font-extrabold text-[#024425] tabular-nums mt-0.5">
                                    {{ selectedItem.realization_percent }}%
                                </span>
                            </div>
                            <div class="p-3.5 rounded-sm bg-slate-50 border border-slate-200/80">
                                <span class="block text-[10px] font-extrabold uppercase text-slate-500">Target Nasional</span>
                                <span class="block text-xl font-extrabold text-slate-800 tabular-nums mt-0.5">
                                    {{ selectedItem.target_percent }}%
                                </span>
                            </div>
                        </div>

                        <div v-if="selectedItem.regional_alignment" class="p-3.5 rounded-sm bg-slate-50 border border-slate-200/80 text-xs">
                            <strong class="block text-[#024425] mb-0.5">Sinkronisasi dengan Perencanaan Daerah:</strong>
                            <span class="text-slate-600">{{ selectedItem.regional_alignment }}</span>
                        </div>

                        <div class="pt-3 border-t border-slate-100 flex justify-end">
                            <button
                                type="button"
                                class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                                @click="selectedItem = null"
                            >
                                Tutup
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

<style scoped>
:deep(.osm-clean-tiles) {
    filter: grayscale(78%) brightness(1.06) contrast(0.92);
}

:deep(.bapperida-pn-tooltip) {
    font-family: 'Plus Jakarta Sans', sans-serif;
    font-size: 11px;
    font-weight: 700;
    color: #024425;
    border-radius: 4px;
    border: 1px solid #cbd5e1;
    padding: 4px 8px;
}
</style>

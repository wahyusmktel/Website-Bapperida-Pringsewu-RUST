<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    BarChart3,
    TrendingUp,
    TrendingDown,
    Activity,
    MapPin,
    ChevronRight,
    RotateCcw,
} from 'lucide-vue-next';

export interface HomeStatsConfig {
    section_enabled: boolean;
    eyebrow: string;
    title: string;
    subtitle: string;
    show_capaian_trend: boolean;
    show_poverty_trend: boolean;
    show_stunting_trend: boolean;
    show_poverty_map: boolean;
}

export interface DevelopmentTrendItem {
    id: string;
    indicator_code: string;
    indicator_name: string;
    unit: string;
    year: number;
    realization: number;
    target: number;
}

export interface PovertyTrendItem {
    id: string;
    year: number;
    poverty_rate: number;
    poor_population_thousands: number;
    target_rate: number;
}

export interface StuntingTrendItem {
    id: string;
    year: number;
    ssgi_rate: number;
    eppgbm_rate: number;
    target_rate: number;
}

export interface GisDistrictItem {
    id: string;
    name: string;
    population: number;
    villages_count: number;
    poverty_rate: number;
    stunting_rate: number;
}

interface Props {
    config?: HomeStatsConfig;
    developmentTrends?: DevelopmentTrendItem[];
    povertyTrends?: PovertyTrendItem[];
    stuntingTrends?: StuntingTrendItem[];
    gisDistricts?: GisDistrictItem[];
}

const props = defineProps<Props>();

const cfg = computed<HomeStatsConfig>(() => ({
    section_enabled: props.config?.section_enabled ?? true,
    eyebrow: props.config?.eyebrow || 'Data & Statistik Pembangunan Daerah',
    title: props.config?.title || 'Grafik Capaian & Peta Statistik Kabupaten Pringsewu',
    subtitle:
        props.config?.subtitle ||
        'Visualisasi data strategis yang tersinkron langsung dari modul Capaian Pembangunan, Penanggulangan Kemiskinan, Percepatan Stunting, dan WebGIS Kabupaten Pringsewu.',
    show_capaian_trend: props.config?.show_capaian_trend ?? true,
    show_poverty_trend: props.config?.show_poverty_trend ?? true,
    show_stunting_trend: props.config?.show_stunting_trend ?? true,
    show_poverty_map: props.config?.show_poverty_map ?? true,
}));

const anyVisible = computed(
    () =>
        cfg.value.section_enabled &&
        (cfg.value.show_capaian_trend ||
            cfg.value.show_poverty_trend ||
            cfg.value.show_stunting_trend ||
            cfg.value.show_poverty_map)
);

// ================= 1. CAPAIAN PEMBANGUNAN (REALISASI VS TARGET) =================
const trendIndicators = computed(() => {
    const map = new Map<string, { code: string; name: string; unit: string }>();
    for (const row of props.developmentTrends ?? []) {
        if (!map.has(row.indicator_code)) {
            map.set(row.indicator_code, {
                code: row.indicator_code,
                name: row.indicator_name,
                unit: row.unit,
            });
        }
    }
    return Array.from(map.values());
});

const selectedIndicator = ref<string>(trendIndicators.value[0]?.code || 'IPM');
const capaianChartType = ref<'line' | 'bar'>('line');
const hoveredCapaianIdx = ref<number | null>(null);
const hoveredPovertyIdx = ref<number | null>(null);
const hoveredStuntingIdx = ref<number | null>(null);

const activeTrendRows = computed(() => {
    const code = trendIndicators.value.some((i) => i.code === selectedIndicator.value)
        ? selectedIndicator.value
        : trendIndicators.value[0]?.code || '';
    return (props.developmentTrends ?? [])
        .filter((r) => r.indicator_code === code)
        .sort((a, b) => a.year - b.year);
});

const activeIndicatorMeta = computed(
    () =>
        trendIndicators.value.find((i) => i.code === selectedIndicator.value) ??
        trendIndicators.value[0] ?? { code: 'IPM', name: 'Indeks Pembangunan Manusia', unit: 'Poin' }
);

const capaianChart = computed(() => {
    const rows = activeTrendRows.value;
    if (rows.length === 0) return { points: [], realPath: '', targetPath: '', areaPath: '', yTicks: [] };
    const W = 1000;
    const H = 230;
    const padL = 46;
    const padR = 26;
    const padT = 24;
    const padB = 34;
    const vals = rows.flatMap((r) => [r.realization, r.target]);
    const minRaw = Math.min(...vals);
    const maxRaw = Math.max(...vals);
    const span = Math.max(0.5, maxRaw - minRaw);
    const minV = Math.max(0, minRaw - span * 0.25);
    const maxV = maxRaw + span * 0.22;

    const xOf = (i: number) =>
        rows.length === 1
            ? (padL + W - padR) / 2
            : padL + 36 + (i / (rows.length - 1)) * (W - padL - padR - 72);
    const yOf = (v: number) => padT + ((maxV - v) / (maxV - minV)) * (H - padT - padB);
    const baseY = H - padB;

    const points = rows.map((r, i) => ({
        year: r.year,
        realization: r.realization,
        target: r.target,
        x: xOf(i),
        yReal: yOf(r.realization),
        yTarget: yOf(r.target),
        hReal: Math.max(4, baseY - yOf(r.realization)),
        hTarget: Math.max(4, baseY - yOf(r.target)),
    }));

    const realPath = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.yReal.toFixed(1)}`).join(' ');
    const targetPath = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.yTarget.toFixed(1)}`).join(' ');
    const areaPath =
        points.length > 0
            ? `${realPath} L ${points[points.length - 1].x.toFixed(1)} ${baseY} L ${points[0].x.toFixed(1)} ${baseY} Z`
            : '';

    const yTicks = [0, 0.5, 1].map((t) => {
        const val = maxV - t * (maxV - minV);
        return { y: padT + t * (H - padT - padB), label: val.toFixed(1) };
    });

    return { points, realPath, targetPath, areaPath, yTicks, baseY };
});

// ================= 2. KEMISKINAN (P0) =================
const povertySorted = computed(() =>
    [...(props.povertyTrends ?? [])].sort((a, b) => a.year - b.year)
);
const latestPoverty = computed(() => povertySorted.value[povertySorted.value.length - 1] ?? null);

const povertyChart = computed(() => {
    const rows = povertySorted.value;
    if (rows.length === 0) return { points: [], realPath: '', targetPath: '', areaPath: '' };
    const W = 560;
    const H = 195;
    const padL = 28;
    const padR = 28;
    const padT = 24;
    const padB = 30;
    const vals = rows.flatMap((r) => [r.poverty_rate, r.target_rate]);
    const minV = Math.max(0, Math.min(...vals) - 1.2);
    const maxV = Math.max(...vals) + 1.0;

    const xOf = (i: number) =>
        rows.length === 1 ? W / 2 : padL + (i / (rows.length - 1)) * (W - padL - padR);
    const yOf = (v: number) => padT + ((maxV - v) / (maxV - minV)) * (H - padT - padB);

    const points = rows.map((r, i) => ({
        year: r.year,
        rate: r.poverty_rate,
        target: r.target_rate,
        populationThousands: r.poor_population_thousands,
        x: xOf(i),
        yReal: yOf(r.poverty_rate),
        yTarget: yOf(r.target_rate),
    }));
    const realPath = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.yReal.toFixed(1)}`).join(' ');
    const targetPath = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.yTarget.toFixed(1)}`).join(' ');
    const baseY = H - padB;
    const areaPath = `${realPath} L ${points[points.length - 1].x.toFixed(1)} ${baseY} L ${points[0].x.toFixed(1)} ${baseY} Z`;

    return { points, realPath, targetPath, areaPath };
});

// ================= 3. STUNTING =================
const stuntingSorted = computed(() =>
    [...(props.stuntingTrends ?? [])].sort((a, b) => a.year - b.year)
);
const latestStunting = computed(() => stuntingSorted.value[stuntingSorted.value.length - 1] ?? null);

const stuntingChart = computed(() => {
    const rows = stuntingSorted.value;
    if (rows.length === 0) return { points: [], ssgiPath: '', targetPath: '', areaPath: '' };
    const W = 560;
    const H = 195;
    const padL = 28;
    const padR = 28;
    const padT = 24;
    const padB = 30;
    const vals = rows.flatMap((r) => [r.ssgi_rate, r.target_rate]);
    const minV = Math.max(0, Math.min(...vals) - 2.0);
    const maxV = Math.max(...vals) + 2.0;

    const xOf = (i: number) =>
        rows.length === 1 ? W / 2 : padL + (i / (rows.length - 1)) * (W - padL - padR);
    const yOf = (v: number) => padT + ((maxV - v) / (maxV - minV)) * (H - padT - padB);

    const points = rows.map((r, i) => ({
        year: r.year,
        ssgi: r.ssgi_rate,
        eppgbm: r.eppgbm_rate,
        target: r.target_rate,
        x: xOf(i),
        ySsgi: yOf(r.ssgi_rate),
        yTarget: yOf(r.target_rate),
    }));
    const ssgiPath = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.ySsgi.toFixed(1)}`).join(' ');
    const targetPath = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.yTarget.toFixed(1)}`).join(' ');
    const baseY = H - padB;
    const areaPath = `${ssgiPath} L ${points[points.length - 1].x.toFixed(1)} ${baseY} L ${points[0].x.toFixed(1)} ${baseY} Z`;

    return { points, ssgiPath, targetPath, areaPath };
});

// ================= 4. PETA SPASIAL KEMISKINAN 9 KECAMATAN =================
const mapContainerRef = ref<HTMLElement | null>(null);
const selectedDistrict = ref<GisDistrictItem | null>(
    (props.gisDistricts ?? []).find((d) => d.name.toLowerCase().includes('pringsewu')) ??
        props.gisDistricts?.[0] ??
        null
);

let mapInstance: L.Map | null = null;
let kecLayer: L.GeoJSON | null = null;

const normalizeKecName = (raw: string) =>
    raw
        .toLowerCase()
        .replace(/^kecamatan\s+/i, '')
        .replace(/^kec\.?\s+/i, '')
        .replace(/[^a-z0-9]/g, '');

const povertyColor = (rate: number): string => {
    if (rate >= 11.0) return '#b91c1c';
    if (rate >= 9.5) return '#ea580c';
    if (rate >= 8.2) return '#d97706';
    return '#006c3a';
};

const povertyStatusLabel = (rate: number): string => {
    if (rate >= 11.0) return 'Prioritas Tinggi';
    if (rate >= 9.5) return 'Waspada';
    if (rate >= 8.2) return 'Moderat';
    return 'Terkendali';
};

const resetMapView = () => {
    if (mapInstance && kecLayer) {
        mapInstance.fitBounds(kecLayer.getBounds(), { padding: [16, 16] });
    }
};

const initPovertyMap = async () => {
    if (!cfg.value.show_poverty_map || !mapContainerRef.value) return;
    mapInstance = L.map(mapContainerRef.value, {
        center: [-5.358, 104.975],
        zoom: 11,
        scrollWheelZoom: false,
    });

    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '&copy; OpenStreetMap',
        maxZoom: 17,
    }).addTo(mapInstance);

    try {
        const [kecRes, kabRes] = await Promise.all([
            fetch('/geojson/kecamatan.geojson'),
            fetch('/geojson/kabupaten.geojson'),
        ]);
        const kecData = await kecRes.json();
        const kabData = await kabRes.json();

        const districtLookup = new Map<string, GisDistrictItem>();
        for (const d of props.gisDistricts ?? []) {
            districtLookup.set(normalizeKecName(d.name), d);
        }

        kecLayer = L.geoJSON(kecData, {
            style: (feature: any) => {
                const rawName =
                    feature?.properties?.nm_kecamatan ||
                    feature?.properties?.NAMOBJ ||
                    feature?.properties?.WADMKC ||
                    feature?.properties?.name ||
                    '';
                const matched = districtLookup.get(normalizeKecName(rawName));
                const rate = matched?.poverty_rate ?? 8.5;
                return {
                    fillColor: povertyColor(rate),
                    weight: 1.5,
                    color: '#ffffff',
                    fillOpacity: 0.78,
                };
            },
            onEachFeature: (feature: any, layer: L.Layer) => {
                const rawName =
                    feature?.properties?.nm_kecamatan ||
                    feature?.properties?.NAMOBJ ||
                    feature?.properties?.WADMKC ||
                    feature?.properties?.name ||
                    '';
                const matched = districtLookup.get(normalizeKecName(rawName));
                const label = matched
                    ? `<strong>${matched.name}</strong><br/>Kemiskinan: <strong>${matched.poverty_rate.toFixed(2)}%</strong>`
                    : rawName;
                layer.bindTooltip(label, { sticky: true, direction: 'top' });
                layer.on('click', () => {
                    if (matched) {
                        selectedDistrict.value = matched;
                    }
                });
            },
        }).addTo(mapInstance);

        L.geoJSON(kabData, {
            interactive: false,
            style: {
                color: '#024425',
                weight: 2.2,
                dashArray: '5,4',
                fillOpacity: 0,
            },
        }).addTo(mapInstance);

        mapInstance.fitBounds(kecLayer.getBounds(), { padding: [16, 16] });
    } catch {
        // fallback silently if geojson unavailable
    }
};

onMounted(() => {
    void initPovertyMap();
});

onUnmounted(() => {
    if (mapInstance) {
        mapInstance.remove();
        mapInstance = null;
    }
});
</script>

<template>
    <section
        v-if="anyVisible"
        class="relative overflow-hidden py-16 sm:py-20 text-slate-800 border-b border-slate-200/80"
        aria-label="Statistik dan Grafik Pembangunan Kabupaten Pringsewu"
    >
        <!-- Background Motif Tapis Pringsewu dengan Gradiasi Transparan Soft -->
        <div
            class="absolute inset-0 bg-cover bg-bottom bg-no-repeat pointer-events-none"
            style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
            aria-hidden="true"
        />
        <div
            class="absolute inset-0 bg-gradient-to-b from-[#F8FAFC]/90 via-white/55 via-45% to-[#024425]/85 pointer-events-none"
            aria-hidden="true"
        />
        <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-9">
            <!-- Section Header -->
            <div class="flex flex-col md:flex-row md:items-end justify-between gap-4 border-b border-[#024425]/15 pb-5">
                <div>
                    <span class="inline-flex items-center gap-2 text-xs font-bold text-[#006c3a] uppercase tracking-[0.16em]">
                        <span class="w-5 h-[2px] bg-[#006c3a]" aria-hidden="true" />
                        <span>{{ cfg.eyebrow }}</span>
                    </span>
                    <h2 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight mt-1.5">
                        {{ cfg.title }}
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-600 mt-1 max-w-2xl leading-relaxed">
                        {{ cfg.subtitle }}
                    </p>
                </div>

                <Link
                    href="/capaian-pembangunan"
                    class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-xs font-bold text-white shadow-xs transition-colors self-start md:self-auto shrink-0"
                >
                    <span>Dashboard Capaian Lengkap</span>
                    <ChevronRight class="w-4 h-4" />
                </Link>
            </div>

            <!-- 1. FULL-WIDTH CARD: VISUALISASI TREN TAHUNAN (REALISASI VS TARGET) -->
            <div
                v-if="cfg.show_capaian_trend && activeTrendRows.length > 0"
                class="bg-white rounded-xl border border-white/15 shadow-lg p-5 sm:p-6 text-slate-800 space-y-5"
            >
                <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-3 border-b border-slate-100 pb-4">
                    <div class="space-y-1">
                        <div class="flex items-center gap-2">
                            <BarChart3 class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-base sm:text-lg font-extrabold text-[#024425]">
                                Visualisasi Tren Tahunan (Realisasi vs Target)
                            </h3>
                        </div>
                        <p class="text-xs text-slate-500">
                            {{ activeIndicatorMeta.name }} ({{ activeIndicatorMeta.unit }}) — bersumber langsung dari modul Capaian Pembangunan.
                        </p>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <!-- Switch Jenis Grafik: Garis / Batang -->
                        <div class="inline-flex items-center p-0.5 rounded-lg bg-slate-100 border border-slate-200/80">
                            <button
                                type="button"
                                :class="[
                                    capaianChartType === 'line'
                                        ? 'bg-white text-[#024425] shadow-2xs font-extrabold'
                                        : 'text-slate-500 hover:text-slate-700 font-semibold',
                                    'inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-[11px] transition-all cursor-pointer',
                                ]"
                                @click="capaianChartType = 'line'"
                            >
                                <TrendingUp class="w-3.5 h-3.5" />
                                <span>Garis</span>
                            </button>
                            <button
                                type="button"
                                :class="[
                                    capaianChartType === 'bar'
                                        ? 'bg-white text-[#024425] shadow-2xs font-extrabold'
                                        : 'text-slate-500 hover:text-slate-700 font-semibold',
                                    'inline-flex items-center gap-1 px-2.5 py-1 rounded-md text-[11px] transition-all cursor-pointer',
                                ]"
                                @click="capaianChartType = 'bar'"
                            >
                                <BarChart3 class="w-3.5 h-3.5" />
                                <span>Batang</span>
                            </button>
                        </div>

                        <span class="hidden sm:inline-block w-px h-5 bg-slate-200" aria-hidden="true" />

                        <div class="flex flex-wrap items-center gap-1.5">
                            <button
                                v-for="ind in trendIndicators"
                                :key="ind.code"
                                type="button"
                                :class="[
                                    selectedIndicator === ind.code
                                        ? 'bg-[#024425] text-white border-[#024425]'
                                        : 'bg-slate-50 text-slate-600 border-slate-200 hover:bg-emerald-50 hover:text-[#024425]',
                                    'px-3 py-1.5 rounded-lg border text-[11px] font-bold transition-colors cursor-pointer',
                                ]"
                                @click="selectedIndicator = ind.code"
                            >
                                {{ ind.code }}
                            </button>
                        </div>
                    </div>
                </div>

                <div class="relative w-full overflow-x-auto" @mouseleave="hoveredCapaianIdx = null">
                    <svg viewBox="0 0 1000 230" class="w-full min-w-[640px] h-56 sm:h-64 overflow-visible">
                        <defs>
                            <linearGradient id="homeCapaianFill" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="#006c3a" stop-opacity="0.22" />
                                <stop offset="100%" stop-color="#006c3a" stop-opacity="0.01" />
                            </linearGradient>
                        </defs>
                        <!-- Horizontal Grid -->
                        <g v-for="t in capaianChart.yTicks" :key="t.label">
                            <line x1="46" x2="974" :y1="t.y" :y2="t.y" stroke="#E2E8F0" stroke-dasharray="3,3" />
                            <text x="38" :y="t.y + 4" text-anchor="end" class="fill-slate-400 text-[11px] font-mono">
                                {{ t.label }}
                            </text>
                        </g>
                        <!-- MODE GARIS (LINE CHART) -->
                        <template v-if="capaianChartType === 'line'">
                            <!-- Active Vertical Crosshair -->
                            <line
                                v-if="hoveredCapaianIdx !== null && capaianChart.points[hoveredCapaianIdx]"
                                :x1="capaianChart.points[hoveredCapaianIdx].x"
                                :x2="capaianChart.points[hoveredCapaianIdx].x"
                                y1="16"
                                y2="196"
                                stroke="#006c3a"
                                stroke-width="1.5"
                                stroke-dasharray="4,3"
                                opacity="0.6"
                            />
                            <!-- Area & Lines -->
                            <path :d="capaianChart.areaPath" fill="url(#homeCapaianFill)" />
                            <path :d="capaianChart.targetPath" fill="none" stroke="#D97706" stroke-width="2.2" stroke-dasharray="6,4" />
                            <path :d="capaianChart.realPath" fill="none" stroke="#006c3a" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
                            <!-- Points, Labels & Full-Column Hover Hitboxes -->
                            <g
                                v-for="(pt, idx) in capaianChart.points"
                                :key="pt.year"
                                class="cursor-pointer"
                                @mouseenter="hoveredCapaianIdx = idx"
                            >
                                <rect :x="pt.x - 45" y="10" width="90" height="215" fill="transparent" />
                                <circle
                                    v-if="hoveredCapaianIdx === idx"
                                    :cx="pt.x"
                                    :cy="pt.yReal"
                                    r="11"
                                    fill="#006c3a"
                                    opacity="0.16"
                                />
                                <circle
                                    :cx="pt.x"
                                    :cy="pt.yTarget"
                                    :r="hoveredCapaianIdx === idx ? 5.5 : 4"
                                    fill="#FFFFFF"
                                    stroke="#D97706"
                                    stroke-width="2.2"
                                    class="transition-all"
                                />
                                <circle
                                    :cx="pt.x"
                                    :cy="pt.yReal"
                                    :r="hoveredCapaianIdx === idx ? 7 : 5"
                                    fill="#024425"
                                    stroke="#FFFFFF"
                                    stroke-width="2.2"
                                    class="transition-all"
                                />
                                <text :x="pt.x" :y="pt.yReal - 12" text-anchor="middle" class="fill-[#024425] text-[12px] font-extrabold">
                                    {{ pt.realization }}
                                </text>
                                <text
                                    :x="pt.x"
                                    y="218"
                                    text-anchor="middle"
                                    :class="hoveredCapaianIdx === idx ? 'fill-[#024425] text-[12px] font-extrabold' : 'fill-slate-500 text-[12px] font-bold'"
                                >
                                    {{ pt.year }}
                                </text>
                            </g>
                        </template>

                        <!-- MODE BATANG (GROUPED BAR CHART) -->
                        <template v-else>
                            <line x1="46" x2="974" :y1="capaianChart.baseY" :y2="capaianChart.baseY" stroke="#CBD5E1" stroke-width="1.2" />
                            <g
                                v-for="(pt, idx) in capaianChart.points"
                                :key="`bar-${pt.year}`"
                                class="cursor-pointer"
                                @mouseenter="hoveredCapaianIdx = idx"
                            >
                                <rect :x="pt.x - 48" y="10" width="96" height="215" fill="transparent" />
                                <!-- Hover Column Highlight -->
                                <rect
                                    v-if="hoveredCapaianIdx === idx"
                                    :x="pt.x - 38"
                                    y="16"
                                    width="76"
                                    :height="capaianChart.baseY - 16"
                                    rx="6"
                                    fill="#ECFDF5"
                                    opacity="0.7"
                                />
                                <!-- Batang Realisasi -->
                                <rect
                                    :x="pt.x - 28"
                                    :y="pt.yReal"
                                    width="25"
                                    :height="pt.hReal"
                                    rx="4"
                                    :fill="hoveredCapaianIdx === idx ? '#024425' : '#006c3a'"
                                    class="transition-all"
                                />
                                <text :x="pt.x - 15.5" :y="pt.yReal - 7" text-anchor="middle" class="fill-[#024425] text-[10.5px] font-extrabold">
                                    {{ pt.realization }}
                                </text>
                                <!-- Batang Target -->
                                <rect
                                    :x="pt.x + 3"
                                    :y="pt.yTarget"
                                    width="25"
                                    :height="pt.hTarget"
                                    rx="4"
                                    :fill="hoveredCapaianIdx === idx ? '#D97706' : '#F5B041'"
                                    class="transition-all"
                                />
                                <text :x="pt.x + 15.5" :y="pt.yTarget - 7" text-anchor="middle" class="fill-amber-700 text-[10.5px] font-bold">
                                    {{ pt.target }}
                                </text>
                                <!-- Label Tahun -->
                                <text
                                    :x="pt.x"
                                    y="218"
                                    text-anchor="middle"
                                    :class="hoveredCapaianIdx === idx ? 'fill-[#024425] text-[12px] font-extrabold' : 'fill-slate-500 text-[12px] font-bold'"
                                >
                                    {{ pt.year }}
                                </text>
                            </g>
                        </template>
                    </svg>

                    <!-- Floating Interactive Tooltip -->
                    <div
                        v-if="hoveredCapaianIdx !== null && capaianChart.points[hoveredCapaianIdx]"
                        class="pointer-events-none absolute top-2 z-20 -translate-x-1/2 rounded-lg bg-[#024425] text-white px-3.5 py-2.5 shadow-xl border border-emerald-400/30 text-[11px] min-w-[165px]"
                        :style="{
                            left: `${Math.min(86, Math.max(14, (capaianChart.points[hoveredCapaianIdx].x / 1000) * 100))}%`,
                        }"
                    >
                        <div class="font-extrabold text-emerald-300 border-b border-white/15 pb-1 mb-1.5">
                            Tahun {{ capaianChart.points[hoveredCapaianIdx].year }} • {{ activeIndicatorMeta.code }}
                        </div>
                        <div class="flex justify-between gap-4">
                            <span class="text-emerald-100/80">Realisasi</span>
                            <strong class="tabular-nums">{{ capaianChart.points[hoveredCapaianIdx].realization }} {{ activeIndicatorMeta.unit }}</strong>
                        </div>
                        <div class="flex justify-between gap-4 mt-0.5">
                            <span class="text-amber-300">Target</span>
                            <strong class="tabular-nums">{{ capaianChart.points[hoveredCapaianIdx].target }} {{ activeIndicatorMeta.unit }}</strong>
                        </div>
                    </div>
                </div>

                <div class="flex flex-wrap items-center justify-between gap-3 pt-2 border-t border-slate-100 text-xs">
                    <div class="flex items-center gap-4">
                        <span class="inline-flex items-center gap-1.5 font-semibold text-slate-600">
                            <span class="w-3.5 h-1 rounded-full bg-[#006c3a]" />
                            Realisasi Kabupaten Pringsewu
                        </span>
                        <span class="inline-flex items-center gap-1.5 font-semibold text-slate-600">
                            <span class="w-3.5 h-0.5 border-t-2 border-dashed border-[#D97706]" />
                            Target Perencanaan (RPJMD / RKPD)
                        </span>
                    </div>
                    <Link href="/capaian-pembangunan" class="inline-flex items-center gap-1 font-bold text-[#006c3a] hover:text-[#024425]">
                        <span>Lihat Detail Capaian Pembangunan</span>
                        <ChevronRight class="w-3.5 h-3.5" />
                    </Link>
                </div>
            </div>

            <!-- 2 & 3. TWO-COLUMN CHARTS: KEMISKINAN (P0) & STUNTING -->
            <div
                v-if="cfg.show_poverty_trend || cfg.show_stunting_trend"
                :class="[
                    cfg.show_poverty_trend && cfg.show_stunting_trend ? 'lg:grid-cols-2' : 'lg:grid-cols-1',
                    'grid grid-cols-1 gap-6',
                ]"
            >
                <!-- Kemiskinan P0 -->
                <div
                    v-if="cfg.show_poverty_trend && povertySorted.length > 0"
                    class="bg-white rounded-xl border border-white/15 shadow-lg p-5 sm:p-6 text-slate-800 flex flex-col justify-between space-y-4"
                >
                    <div class="flex items-start justify-between gap-3 border-b border-slate-100 pb-3.5">
                        <div>
                            <div class="flex items-center gap-2">
                                <TrendingDown class="w-4 h-4 text-amber-600" />
                                <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                    Tren Penurunan Persentase Penduduk Miskin (P0)
                                </h3>
                            </div>
                            <p class="text-[11px] text-slate-500 mt-0.5">Kabupaten Pringsewu (Realisasi % vs Target %)</p>
                        </div>
                        <span v-if="latestPoverty" class="px-2.5 py-1 rounded-lg bg-amber-50 border border-amber-200 text-amber-800 text-xs font-extrabold shrink-0 tabular-nums">
                            {{ latestPoverty.poverty_rate.toFixed(2) }}% ({{ latestPoverty.year }})
                        </span>
                    </div>

                    <div class="relative w-full" @mouseleave="hoveredPovertyIdx = null">
                        <svg viewBox="0 0 560 195" class="w-full h-48 overflow-visible">
                            <defs>
                                <linearGradient id="homePovertyFill" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0%" stop-color="#D97706" stop-opacity="0.22" />
                                    <stop offset="100%" stop-color="#D97706" stop-opacity="0.01" />
                                </linearGradient>
                            </defs>
                            <line
                                v-if="hoveredPovertyIdx !== null && povertyChart.points[hoveredPovertyIdx]"
                                :x1="povertyChart.points[hoveredPovertyIdx].x"
                                :x2="povertyChart.points[hoveredPovertyIdx].x"
                                y1="16"
                                y2="165"
                                stroke="#D97706"
                                stroke-width="1.4"
                                stroke-dasharray="4,3"
                                opacity="0.65"
                            />
                            <path :d="povertyChart.areaPath" fill="url(#homePovertyFill)" />
                            <path :d="povertyChart.targetPath" fill="none" stroke="#94A3B8" stroke-width="2" stroke-dasharray="4,4" />
                            <path :d="povertyChart.realPath" fill="none" stroke="#D97706" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round" />
                            <g
                                v-for="(pt, idx) in povertyChart.points"
                                :key="pt.year"
                                class="cursor-pointer"
                                @mouseenter="hoveredPovertyIdx = idx"
                            >
                                <rect :x="pt.x - 42" y="10" width="84" height="180" fill="transparent" />
                                <circle v-if="hoveredPovertyIdx === idx" :cx="pt.x" :cy="pt.yReal" r="10" fill="#D97706" opacity="0.18" />
                                <circle
                                    :cx="pt.x"
                                    :cy="pt.yReal"
                                    :r="hoveredPovertyIdx === idx ? 6.5 : 4.5"
                                    fill="#D97706"
                                    stroke="#FFFFFF"
                                    stroke-width="2"
                                    class="transition-all"
                                />
                                <text :x="pt.x" :y="pt.yReal - 10" text-anchor="middle" class="fill-amber-900 text-[11px] font-extrabold">
                                    {{ pt.rate.toFixed(2) }}%
                                </text>
                                <text
                                    :x="pt.x"
                                    y="186"
                                    text-anchor="middle"
                                    :class="hoveredPovertyIdx === idx ? 'fill-amber-900 text-[11px] font-extrabold' : 'fill-slate-500 text-[11px] font-bold'"
                                >
                                    {{ pt.year }}
                                </text>
                            </g>
                        </svg>

                        <div
                            v-if="hoveredPovertyIdx !== null && povertyChart.points[hoveredPovertyIdx]"
                            class="pointer-events-none absolute top-1 z-20 -translate-x-1/2 rounded-lg bg-slate-900 text-white px-3 py-2 shadow-xl border border-amber-400/30 text-[11px] min-w-[160px]"
                            :style="{
                                left: `${Math.min(78, Math.max(22, (povertyChart.points[hoveredPovertyIdx].x / 560) * 100))}%`,
                            }"
                        >
                            <div class="font-extrabold text-amber-300 border-b border-white/15 pb-1 mb-1">
                                Kemiskinan Tahun {{ povertyChart.points[hoveredPovertyIdx].year }}
                            </div>
                            <div class="flex justify-between gap-3">
                                <span class="text-slate-300">Realisasi P0</span>
                                <strong class="tabular-nums">{{ povertyChart.points[hoveredPovertyIdx].rate.toFixed(2) }}%</strong>
                            </div>
                            <div class="flex justify-between gap-3 mt-0.5">
                                <span class="text-slate-300">Target</span>
                                <strong class="tabular-nums">{{ povertyChart.points[hoveredPovertyIdx].target.toFixed(2) }}%</strong>
                            </div>
                            <div v-if="povertyChart.points[hoveredPovertyIdx].populationThousands" class="flex justify-between gap-3 mt-0.5">
                                <span class="text-slate-300">Penduduk</span>
                                <strong class="tabular-nums">{{ povertyChart.points[hoveredPovertyIdx].populationThousands.toFixed(2) }} rb</strong>
                            </div>
                        </div>
                    </div>

                    <div class="pt-2 border-t border-slate-100 flex items-center justify-between text-xs">
                        <span class="text-[11px] text-slate-500">Sumber: Modul Penanggulangan Kemiskinan</span>
                        <Link href="/kemiskinan" class="inline-flex items-center gap-1 font-bold text-[#006c3a] hover:text-[#024425]">
                            <span>Lihat Detail</span>
                            <ChevronRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </div>

                <!-- Stunting -->
                <div
                    v-if="cfg.show_stunting_trend && stuntingSorted.length > 0"
                    class="bg-white rounded-xl border border-white/15 shadow-lg p-5 sm:p-6 text-slate-800 flex flex-col justify-between space-y-4"
                >
                    <div class="flex items-start justify-between gap-3 border-b border-slate-100 pb-3.5">
                        <div>
                            <div class="flex items-center gap-2">
                                <Activity class="w-4 h-4 text-[#006c3a]" />
                                <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                    Tren Penurunan Prevalensi Stunting
                                </h3>
                            </div>
                            <p class="text-[11px] text-slate-500 mt-0.5">Kabupaten Pringsewu (SSGI % vs Target Nasional %)</p>
                        </div>
                        <span v-if="latestStunting" class="px-2.5 py-1 rounded-lg bg-emerald-50 border border-emerald-200 text-[#024425] text-xs font-extrabold shrink-0 tabular-nums">
                            {{ latestStunting.ssgi_rate.toFixed(1) }}% ({{ latestStunting.year }})
                        </span>
                    </div>

                    <div class="relative w-full" @mouseleave="hoveredStuntingIdx = null">
                        <svg viewBox="0 0 560 195" class="w-full h-48 overflow-visible">
                            <defs>
                                <linearGradient id="homeStuntingFill" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0%" stop-color="#006c3a" stop-opacity="0.22" />
                                    <stop offset="100%" stop-color="#006c3a" stop-opacity="0.01" />
                                </linearGradient>
                            </defs>
                            <line
                                v-if="hoveredStuntingIdx !== null && stuntingChart.points[hoveredStuntingIdx]"
                                :x1="stuntingChart.points[hoveredStuntingIdx].x"
                                :x2="stuntingChart.points[hoveredStuntingIdx].x"
                                y1="16"
                                y2="165"
                                stroke="#006c3a"
                                stroke-width="1.4"
                                stroke-dasharray="4,3"
                                opacity="0.65"
                            />
                            <path :d="stuntingChart.areaPath" fill="url(#homeStuntingFill)" />
                            <path :d="stuntingChart.targetPath" fill="none" stroke="#94A3B8" stroke-width="2" stroke-dasharray="4,4" />
                            <path :d="stuntingChart.ssgiPath" fill="none" stroke="#006c3a" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round" />
                            <g
                                v-for="(pt, idx) in stuntingChart.points"
                                :key="pt.year"
                                class="cursor-pointer"
                                @mouseenter="hoveredStuntingIdx = idx"
                            >
                                <rect :x="pt.x - 42" y="10" width="84" height="180" fill="transparent" />
                                <circle v-if="hoveredStuntingIdx === idx" :cx="pt.x" :cy="pt.ySsgi" r="10" fill="#006c3a" opacity="0.18" />
                                <circle
                                    :cx="pt.x"
                                    :cy="pt.ySsgi"
                                    :r="hoveredStuntingIdx === idx ? 6.5 : 4.5"
                                    fill="#006c3a"
                                    stroke="#FFFFFF"
                                    stroke-width="2"
                                    class="transition-all"
                                />
                                <text :x="pt.x" :y="pt.ySsgi - 10" text-anchor="middle" class="fill-[#024425] text-[11px] font-extrabold">
                                    {{ pt.ssgi.toFixed(1) }}%
                                </text>
                                <text
                                    :x="pt.x"
                                    y="186"
                                    text-anchor="middle"
                                    :class="hoveredStuntingIdx === idx ? 'fill-[#024425] text-[11px] font-extrabold' : 'fill-slate-500 text-[11px] font-bold'"
                                >
                                    {{ pt.year }}
                                </text>
                            </g>
                        </svg>

                        <div
                            v-if="hoveredStuntingIdx !== null && stuntingChart.points[hoveredStuntingIdx]"
                            class="pointer-events-none absolute top-1 z-20 -translate-x-1/2 rounded-lg bg-[#024425] text-white px-3 py-2 shadow-xl border border-emerald-400/30 text-[11px] min-w-[160px]"
                            :style="{
                                left: `${Math.min(78, Math.max(22, (stuntingChart.points[hoveredStuntingIdx].x / 560) * 100))}%`,
                            }"
                        >
                            <div class="font-extrabold text-emerald-300 border-b border-white/15 pb-1 mb-1">
                                Stunting Tahun {{ stuntingChart.points[hoveredStuntingIdx].year }}
                            </div>
                            <div class="flex justify-between gap-3">
                                <span class="text-emerald-100/80">SSGI / SKI</span>
                                <strong class="tabular-nums">{{ stuntingChart.points[hoveredStuntingIdx].ssgi.toFixed(1) }}%</strong>
                            </div>
                            <div v-if="stuntingChart.points[hoveredStuntingIdx].eppgbm" class="flex justify-between gap-3 mt-0.5">
                                <span class="text-emerald-100/80">e-PPGBM</span>
                                <strong class="tabular-nums">{{ stuntingChart.points[hoveredStuntingIdx].eppgbm.toFixed(1) }}%</strong>
                            </div>
                            <div class="flex justify-between gap-3 mt-0.5">
                                <span class="text-slate-300">Target</span>
                                <strong class="tabular-nums">{{ stuntingChart.points[hoveredStuntingIdx].target.toFixed(1) }}%</strong>
                            </div>
                        </div>
                    </div>

                    <div class="pt-2 border-t border-slate-100 flex items-center justify-between text-xs">
                        <span class="text-[11px] text-slate-500">Sumber: Modul Percepatan Stunting (TPPS)</span>
                        <Link href="/stunting" class="inline-flex items-center gap-1 font-bold text-[#006c3a] hover:text-[#024425]">
                            <span>Lihat Detail</span>
                            <ChevronRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </div>
            </div>

            <!-- 4. PETA SPASIAL TINGKAT KEMISKINAN 9 KECAMATAN -->
            <div
                v-if="cfg.show_poverty_map"
                class="bg-white rounded-xl border border-white/15 shadow-lg overflow-hidden text-slate-800"
            >
                <div class="px-5 sm:px-6 py-4 border-b border-slate-100 flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <div class="flex items-center gap-2">
                            <MapPin class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-base sm:text-lg font-extrabold text-[#024425]">
                                Peta Spasial Tingkat Kemiskinan 9 Kecamatan
                            </h3>
                        </div>
                        <p class="text-xs text-slate-500">
                            Tersinkron otomatis dengan data spasial WebGIS Kabupaten Pringsewu. Klik wilayah kecamatan untuk melihat ringkasan indikator.
                        </p>
                    </div>
                    <div class="flex items-center gap-2">
                        <button
                            type="button"
                            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 text-xs font-bold text-slate-700 cursor-pointer"
                            @click="resetMapView"
                        >
                            <RotateCcw class="w-3.5 h-3.5" />
                            <span>Reset Peta</span>
                        </button>
                        <Link
                            href="/kemiskinan"
                            class="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors"
                        >
                            <span>Buka Halaman Kemiskinan</span>
                            <ChevronRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12">
                    <div class="lg:col-span-8 relative">
                        <div ref="mapContainerRef" class="w-full h-[340px] sm:h-[380px] z-10" />
                        <!-- Legenda Peta Kemiskinan -->
                        <div class="absolute bottom-3 left-3 z-[400] bg-white/95 backdrop-blur-xs rounded-lg border border-slate-200 shadow-md px-3 py-2 text-[10px] space-y-1 pointer-events-none">
                            <span class="block font-extrabold uppercase tracking-wider text-[#024425]">Legenda Kemiskinan (%)</span>
                            <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#b91c1c]" /><span>Prioritas Tinggi (&ge; 11,0%)</span></div>
                            <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#ea580c]" /><span>Waspada (9,5% – 10,9%)</span></div>
                            <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#d97706]" /><span>Moderat (8,2% – 9,4%)</span></div>
                            <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#006c3a]" /><span>Terkendali (&lt; 8,2%)</span></div>
                        </div>
                    </div>
                    <div class="lg:col-span-4 p-5 sm:p-6 bg-slate-50/70 border-t lg:border-t-0 lg:border-l border-slate-100 flex flex-col justify-between space-y-5">
                        <div v-if="selectedDistrict" class="space-y-4">
                            <div>
                                <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                    Kecamatan Terpilih
                                </span>
                                <h4 class="text-lg font-extrabold text-[#024425] mt-0.5">
                                    {{ selectedDistrict.name }}
                                </h4>
                                <span class="inline-block mt-1 px-2.5 py-0.5 rounded-md bg-emerald-50 border border-emerald-200 text-[#024425] text-[11px] font-bold">
                                    {{ povertyStatusLabel(selectedDistrict.poverty_rate) }}
                                </span>
                            </div>

                            <div class="grid grid-cols-2 gap-3">
                                <div class="bg-white rounded-lg border border-slate-200/80 p-3">
                                    <span class="block text-[10px] font-bold uppercase text-slate-400">Kemiskinan</span>
                                    <span class="text-xl font-extrabold text-[#024425] tabular-nums">
                                        {{ selectedDistrict.poverty_rate.toFixed(2) }}%
                                    </span>
                                </div>
                                <div class="bg-white rounded-lg border border-slate-200/80 p-3">
                                    <span class="block text-[10px] font-bold uppercase text-slate-400">Pekon / Kel</span>
                                    <span class="text-xl font-extrabold text-slate-900 tabular-nums">
                                        {{ selectedDistrict.villages_count }}
                                    </span>
                                </div>
                            </div>

                            <div class="bg-white rounded-lg border border-slate-200/80 p-3 space-y-1.5 text-xs">
                                <div class="flex justify-between">
                                    <span class="text-slate-500">Jumlah Penduduk</span>
                                    <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.population.toLocaleString('id-ID') }} jiwa</strong>
                                </div>
                                <div class="flex justify-between">
                                    <span class="text-slate-500">Prevalensi Stunting</span>
                                    <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.stunting_rate.toFixed(1) }}%</strong>
                                </div>
                            </div>
                        </div>

                        <div class="space-y-2 pt-2 border-t border-slate-200/80">
                            <span class="block text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                Pilih Cepat Kecamatan
                            </span>
                            <div class="flex flex-wrap gap-1.5">
                                <button
                                    v-for="d in props.gisDistricts ?? []"
                                    :key="d.id"
                                    type="button"
                                    :class="[
                                        selectedDistrict?.id === d.id
                                            ? 'bg-[#024425] text-white border-[#024425]'
                                            : 'bg-white text-slate-600 border-slate-200 hover:bg-emerald-50',
                                        'px-2.5 py-1 rounded-md border text-[11px] font-bold transition-colors cursor-pointer',
                                    ]"
                                    @click="selectedDistrict = d"
                                >
                                    {{ d.name.replace(/^Kecamatan\s+/i, '') }}
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>
</template>

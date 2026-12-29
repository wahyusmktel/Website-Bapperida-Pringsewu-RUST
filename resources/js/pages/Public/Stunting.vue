<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Home,
    ChevronRight,
    HeartPulse,
    TrendingDown,
    MapPin,
    Layers,
    ShieldCheck,
    Newspaper,
    Building2,
    CheckCircle2,
    RotateCcw,
    ArrowRight,
    Calendar,
    Activity,
} from 'lucide-vue-next';

interface StuntingTrendItem {
    id: string;
    year: number;
    ssgi_rate: number;
    eppgbm_rate: number;
    target_rate: number;
    lokus_villages_count: number;
    notes: string | null;
}

interface StuntingActionItem {
    id: string;
    category: 'aksi_konvergensi' | 'gizi_spesifik' | 'gizi_sensitif' | 'lokus_pekon' | string;
    step_number: number;
    title: string;
    district_name: string | null;
    target_label: string | null;
    progress_percent: number;
    lead_opd: string;
    description: string;
}

interface GisDistrictItem {
    id: string;
    name: string;
    population: number;
    villages_count: number;
    stunting_rate: number;
    poverty_rate: number;
    data_year: number;
}

interface StuntingNewsItem {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    featured_image: string | null;
    published_at: string;
}

interface Props {
    trends: StuntingTrendItem[];
    actions: StuntingActionItem[];
    districts: GisDistrictItem[];
    stuntingNews: StuntingNewsItem[];
}

const props = defineProps<Props>();

type SectionTab = 'ringkasan' | 'konvergensi' | 'intervensi' | 'lokus' | 'berita';
const activeSection = ref<SectionTab>('ringkasan');

const sectionMenus: { key: SectionTab; label: string; icon: typeof HeartPulse }[] = [
    { key: 'ringkasan', label: 'Ringkasan & Peta Sebaran', icon: Activity },
    { key: 'konvergensi', label: '8 Aksi Konvergensi', icon: Layers },
    { key: 'intervensi', label: 'Fokus Intervensi', icon: ShieldCheck },
    { key: 'lokus', label: 'Lokus Pekon & Kecamatan', icon: MapPin },
    { key: 'berita', label: 'Berita & Publikasi', icon: Newspaper },
];

const latestTrend = computed(() => props.trends[props.trends.length - 1] ?? null);
const firstTrend = computed(() => props.trends[0] ?? null);

const totalDrop = computed(() => {
    if (!firstTrend.value || !latestTrend.value) return '0,0';
    const diff = firstTrend.value.ssgi_rate - latestTrend.value.ssgi_rate;
    return diff.toFixed(1).replace('.', ',');
});

const konvergensiActions = computed(() =>
    props.actions.filter((a) => a.category === 'aksi_konvergensi')
);
const spesifikActions = computed(() =>
    props.actions.filter((a) => a.category === 'gizi_spesifik')
);
const sensitifActions = computed(() =>
    props.actions.filter((a) => a.category === 'gizi_sensitif')
);
const lokusActions = computed(() =>
    props.actions.filter((a) => a.category === 'lokus_pekon')
);

// --- SVG TREND CHART (SSGI/SKI vs e-PPGBM vs TARGET) ---
const hoveredIdx = ref<number | null>(null);
const chartW = 640;
const chartH = 230;
const padL = 42;
const padR = 24;
const padT = 22;
const padB = 34;

const maxVal = computed(() => {
    const vals = props.trends.flatMap((t) => [t.ssgi_rate, t.eppgbm_rate, t.target_rate]);
    const m = Math.max(22, ...vals);
    return Math.ceil(m / 5) * 5;
});

const chartPoints = computed(() => {
    const list = props.trends;
    if (list.length === 0) return [];
    const innerW = chartW - padL - padR;
    const innerH = chartH - padT - padB;
    const stepX = list.length > 1 ? innerW / (list.length - 1) : 0;

    return list.map((t, i) => {
        const x = list.length > 1 ? padL + i * stepX : padL + innerW / 2;
        const yFor = (v: number) => padT + innerH * (1 - v / maxVal.value);
        return {
            ...t,
            x,
            ySsgi: yFor(t.ssgi_rate),
            yEppgbm: yFor(t.eppgbm_rate),
            yTarget: yFor(t.target_rate),
        };
    });
});

const toPolyline = (pts: { x: number; y: number }[]) =>
    pts.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' ');

const ssgiLine = computed(() =>
    toPolyline(chartPoints.value.map((p) => ({ x: p.x, y: p.ySsgi })))
);
const eppgbmLine = computed(() =>
    toPolyline(chartPoints.value.map((p) => ({ x: p.x, y: p.yEppgbm })))
);
const targetLine = computed(() =>
    toPolyline(chartPoints.value.map((p) => ({ x: p.x, y: p.yTarget })))
);

const ssgiArea = computed(() => {
    const pts = chartPoints.value;
    if (pts.length === 0) return '';
    const baseY = chartH - padB;
    const linePart = pts.map((p) => `${p.x.toFixed(1)},${p.ySsgi.toFixed(1)}`).join(' L ');
    return `M ${pts[0].x.toFixed(1)},${baseY} L ${linePart} L ${pts[pts.length - 1].x.toFixed(1)},${baseY} Z`;
});

const yTicks = computed(() => {
    const m = maxVal.value;
    const innerH = chartH - padT - padB;
    return [0, 0.25, 0.5, 0.75, 1].map((f) => ({
        val: (m * f).toFixed(0),
        y: padT + innerH * (1 - f),
    }));
});

// --- LIVE LEAFLET CHOROPLETH MAP SEBARAN STUNTING 9 KECAMATAN ---
const mapEl = ref<HTMLDivElement | null>(null);
const mapLoading = ref(true);
const selectedDistrict = ref<GisDistrictItem | null>(props.districts[0] ?? null);
let map: L.Map | null = null;
let borderLayer: L.GeoJSON | null = null;

const normalizeDistrictKey = (name?: string | null) =>
    (name ?? '').toLowerCase().replace(/\s+/g, '').trim();

const districtLookup = computed(() => {
    const m = new Map<string, GisDistrictItem>();
    for (const d of props.districts) {
        m.set(normalizeDistrictKey(d.name), d);
    }
    return m;
});

const stuntingColor = (rate: number): string => {
    if (rate >= 15.0) return '#b91c1c';
    if (rate >= 13.8) return '#ea580c';
    if (rate >= 12.8) return '#f59e0b';
    return '#006c3a';
};

const stuntingBadge = (rate: number) => {
    if (rate >= 15.0) return { label: 'Fokus Konvergensi', cls: 'bg-rose-50 text-rose-800 border-rose-200' };
    if (rate >= 13.8) return { label: 'Waspada', cls: 'bg-orange-50 text-orange-800 border-orange-200' };
    if (rate >= 12.8) return { label: 'Moderat', cls: 'bg-amber-50 text-amber-800 border-amber-200' };
    return { label: 'Terkendali', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' };
};

const initMap = async () => {
    if (!mapEl.value) return;
    if (map) {
        map.remove();
        map = null;
    }
    mapLoading.value = true;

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
            L.geoJSON(kecData, {
                style: (feature) => {
                    const nm = (feature?.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan || '';
                    const d = districtLookup.value.get(normalizeDistrictKey(nm));
                    return {
                        fillColor: d ? stuntingColor(d.stunting_rate) : '#94a3b8',
                        weight: 1.4,
                        color: '#ffffff',
                        fillOpacity: 0.72,
                    };
                },
                onEachFeature: (feature, layer) => {
                    const nm = (feature.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan || '';
                    const d = districtLookup.value.get(normalizeDistrictKey(nm));
                    if (d) {
                        layer.bindTooltip(
                            `<strong>Kec. ${d.name}</strong><br/>Prevalensi Stunting: <strong>${d.stunting_rate}%</strong>`,
                            { sticky: true }
                        );
                        layer.on('click', () => {
                            selectedDistrict.value = d;
                        });
                    }
                },
            }).addTo(map);
        }

        if (kabRes.ok) {
            const kabData = await kabRes.json();
            borderLayer = L.geoJSON(kabData, {
                style: {
                    fillOpacity: 0,
                    color: '#0f172a',
                    weight: 2.2,
                    dashArray: '5,4',
                },
                interactive: false,
            }).addTo(map);
            map.fitBounds(borderLayer.getBounds(), { padding: [16, 16] });
        }
    } catch {
        // Fallback center
    } finally {
        mapLoading.value = false;
    }
};

const resetMap = () => {
    if (!map) return;
    if (borderLayer) {
        map.fitBounds(borderLayer.getBounds(), { padding: [16, 16] });
    } else {
        map.setView([-5.358, 104.975], 11);
    }
};

const formatDate = (iso: string) => {
    try {
        return new Intl.DateTimeFormat('id-ID', {
            day: 'numeric',
            month: 'short',
            year: 'numeric',
        }).format(new Date(iso));
    } catch {
        return '';
    }
};

onMounted(() => {
    if (activeSection.value === 'ringkasan') {
        initMap();
    }
});

watch(activeSection, async (val) => {
    if (val === 'ringkasan') {
        await nextTick();
        initMap();
    } else if (map) {
        map.remove();
        map = null;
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
        <title>Percepatan Penurunan Stunting - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Dashboard konvergensi percepatan penurunan stunting Kabupaten Pringsewu: tren prevalensi SSGI/SKI & e-PPGBM, peta sebaran 9 kecamatan, 8 Aksi Konvergensi, intervensi gizi spesifik & sensitif, serta lokus pekon."
        />
        <meta property="og:title" content="Percepatan Penurunan Stunting - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pemantauan TPPS, 8 Aksi Konvergensi, grafik tren prevalensi, dan peta spasial stunting Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Percepatan Penurunan Stunting">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Percepatan Penurunan Stunting</span>
                </nav>
            </div>
        </div>

        <!-- Hero Header -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-9 sm:py-12">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2.5 max-w-2xl">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="inline-flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                            <HeartPulse class="w-3.5 h-3.5" />
                            <span>TPPS &amp; 8 Aksi Konvergensi Daerah</span>
                        </span>
                        <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-bold text-[#024425]">
                            Turun {{ totalDrop }}% sejak {{ firstTrend?.year ?? 2021 }}
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Pencegahan &amp; Percepatan Penurunan Stunting Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Portal pemantauan terpadu Tim Percepatan Penurunan Stunting (TPPS) Kabupaten Pringsewu mencakup tren prevalensi SSGI/SKI dan e-PPGBM, peta sebaran 9 kecamatan, 8 Aksi Konvergensi, serta intervensi gizi spesifik dan sensitif.
                    </p>
                </div>

                <!-- 4 KPI Cards -->
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 shrink-0">
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">
                            SSGI/SKI {{ latestTrend?.year ?? 2025 }}
                        </span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">
                            {{ latestTrend?.ssgi_rate ?? 0 }}%
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Data e-PPGBM</span>
                        <span class="block text-lg font-extrabold text-[#006c3a] tabular-nums">
                            {{ latestTrend?.eppgbm_rate ?? 0 }}%
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Target Daerah</span>
                        <span class="block text-lg font-extrabold text-amber-700 tabular-nums">
                            &le; {{ latestTrend?.target_rate ?? 14 }}%
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Pekon Lokus</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">
                            {{ latestTrend?.lokus_villages_count ?? 12 }} Pekon
                        </span>
                    </div>
                </div>
            </div>
        </section>

        <!-- Main Layout -->
        <section class="max-w-7xl mx-auto px-4 sm:px-8 py-8 sm:py-10">
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Left Menu Sidebar -->
                <aside class="lg:col-span-3 space-y-4 lg:sticky lg:top-24">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4">
                        <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] mb-3 pb-2 border-b border-slate-100">
                            Menu Konvergensi Stunting
                        </h2>
                        <nav class="flex lg:flex-col gap-1.5 overflow-x-auto pb-1 lg:pb-0">
                            <button
                                v-for="m in sectionMenus"
                                :key="m.key"
                                type="button"
                                :class="[
                                    activeSection === m.key
                                        ? 'bg-[#024425] text-white shadow-xs'
                                        : 'bg-slate-50 text-slate-700 hover:bg-emerald-50 hover:text-[#024425]',
                                    'flex items-center gap-2.5 px-3.5 py-2.5 rounded-sm text-xs font-bold transition-colors whitespace-nowrap shrink-0 cursor-pointer text-left',
                                ]"
                                @click="activeSection = m.key"
                            >
                                <component :is="m.icon" class="w-4 h-4 shrink-0" />
                                <span>{{ m.label }}</span>
                            </button>
                        </nav>
                    </div>

                    <!-- Highlight Box -->
                    <div class="hidden lg:block bg-[#024425] text-white rounded-md p-4 space-y-2.5">
                        <div class="inline-flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-wider text-emerald-300">
                            <TrendingDown class="w-3.5 h-3.5" />
                            <span>Arah Kebijakan 1000 HPK</span>
                        </div>
                        <p class="text-xs text-emerald-50/90 leading-relaxed">
                            Penurunan stunting dikawal sejak remaja putri, calon pengantin (Elsimil), ibu hamil, hingga balita usia 2 tahun melalui integrasi layanan primer Posyandu di 131 pekon/kelurahan.
                        </p>
                        <Link
                            href="/gis"
                            class="inline-flex items-center gap-1.5 text-xs font-bold text-emerald-300 hover:text-white pt-1"
                        >
                            <span>Buka Peta Tematik WebGIS</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </aside>

                <!-- Main Content -->
                <div class="lg:col-span-9 space-y-6">
                    <!-- TAB 1: RINGKASAN, GRAFIK TREN & PETA SEBARAN -->
                    <template v-if="activeSection === 'ringkasan'">
                        <!-- Grafik Tren Prevalensi Stunting -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 pb-2 border-b border-slate-100">
                                <div>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Tren Penurunan Prevalensi Stunting Kabupaten Pringsewu
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Perbandingan survei nasional (SSGI/SKI), pencatatan riil penimbangan balita (e-PPGBM), dan garis target daerah (%).
                                    </p>
                                </div>
                                <div class="flex flex-wrap items-center gap-3 text-[11px] font-bold">
                                    <span class="inline-flex items-center gap-1.5 text-[#024425]">
                                        <span class="w-2.5 h-2.5 rounded-full bg-[#024425]" /> SSGI/SKI
                                    </span>
                                    <span class="inline-flex items-center gap-1.5 text-[#0284c7]">
                                        <span class="w-2.5 h-2.5 rounded-full bg-[#0284c7]" /> e-PPGBM
                                    </span>
                                    <span class="inline-flex items-center gap-1.5 text-amber-600">
                                        <span class="w-3 h-0.5 bg-amber-500" /> Target
                                    </span>
                                </div>
                            </div>

                            <!-- Interactive SVG Chart -->
                            <div class="w-full overflow-x-auto">
                                <svg
                                    :viewBox="`0 0 ${chartW} ${chartH}`"
                                    class="w-full min-w-[460px] h-auto select-none"
                                    role="img"
                                    aria-label="Grafik Tren Prevalensi Stunting Kabupaten Pringsewu"
                                >
                                    <defs>
                                        <linearGradient id="stuntingAreaGrad" x1="0" y1="0" x2="0" y2="1">
                                            <stop offset="0%" stop-color="#006c3a" stop-opacity="0.22" />
                                            <stop offset="100%" stop-color="#006c3a" stop-opacity="0.01" />
                                        </linearGradient>
                                    </defs>

                                    <!-- Grid Y -->
                                    <g v-for="t in yTicks" :key="t.val">
                                        <line
                                            :x1="padL"
                                            :y1="t.y"
                                            :x2="chartW - padR"
                                            :y2="t.y"
                                            stroke="#e2e8f0"
                                            stroke-dasharray="3,3"
                                        />
                                        <text
                                            :x="padL - 8"
                                            :y="t.y + 4"
                                            text-anchor="end"
                                            class="fill-slate-400 text-[10px] font-semibold"
                                        >
                                            {{ t.val }}%
                                        </text>
                                    </g>

                                    <!-- Area under SSGI -->
                                    <path v-if="ssgiArea" :d="ssgiArea" fill="url(#stuntingAreaGrad)" />

                                    <!-- Target Dashed Line -->
                                    <polyline
                                        v-if="targetLine"
                                        :points="targetLine"
                                        fill="none"
                                        stroke="#d97706"
                                        stroke-width="2"
                                        stroke-dasharray="5,4"
                                    />

                                    <!-- SSGI/SKI Line -->
                                    <polyline
                                        v-if="ssgiLine"
                                        :points="ssgiLine"
                                        fill="none"
                                        stroke="#024425"
                                        stroke-width="3"
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                    />

                                    <!-- e-PPGBM Line -->
                                    <polyline
                                        v-if="eppgbmLine"
                                        :points="eppgbmLine"
                                        fill="none"
                                        stroke="#0284c7"
                                        stroke-width="2.5"
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                    />

                                    <!-- Data Points & Labels -->
                                    <g
                                        v-for="(pt, idx) in chartPoints"
                                        :key="pt.id"
                                        class="cursor-pointer"
                                        @mouseenter="hoveredIdx = idx"
                                        @mouseleave="hoveredIdx = null"
                                    >
                                        <circle
                                            :cx="pt.x"
                                            :cy="pt.ySsgi"
                                            :r="hoveredIdx === idx ? 6.5 : 4.5"
                                            fill="#024425"
                                            stroke="#ffffff"
                                            stroke-width="2"
                                        />
                                        <text
                                            :x="pt.x"
                                            :y="pt.ySsgi - 10"
                                            text-anchor="middle"
                                            class="fill-[#024425] text-[10px] font-extrabold"
                                        >
                                            {{ pt.ssgi_rate }}%
                                        </text>

                                        <circle
                                            :cx="pt.x"
                                            :cy="pt.yEppgbm"
                                            :r="hoveredIdx === idx ? 5.5 : 4"
                                            fill="#0284c7"
                                            stroke="#ffffff"
                                            stroke-width="2"
                                        />
                                        <text
                                            :x="pt.x"
                                            :y="pt.yEppgbm + 15"
                                            text-anchor="middle"
                                            class="fill-[#0369a1] text-[9.5px] font-bold"
                                        >
                                            {{ pt.eppgbm_rate }}%
                                        </text>

                                        <text
                                            :x="pt.x"
                                            :y="chartH - 10"
                                            text-anchor="middle"
                                            class="fill-slate-600 text-[11px] font-bold"
                                        >
                                            {{ pt.year }}
                                        </text>
                                    </g>
                                </svg>
                            </div>

                            <!-- Selected/Latest Note -->
                            <div
                                v-if="hoveredIdx !== null ? chartPoints[hoveredIdx]?.notes : latestTrend?.notes"
                                class="rounded-sm bg-emerald-50/70 border border-emerald-200/80 px-3.5 py-2 text-xs text-[#024425] font-medium"
                            >
                                <strong>Tahun {{ hoveredIdx !== null ? chartPoints[hoveredIdx]?.year : latestTrend?.year }}:</strong>
                                {{ hoveredIdx !== null ? chartPoints[hoveredIdx]?.notes : latestTrend?.notes }}
                            </div>
                        </div>

                        <!-- Live Choropleth Map Sebaran Stunting 9 Kecamatan -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                            <div class="px-5 py-4 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                                <div>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Peta Spasial Prevalensi Stunting 9 Kecamatan
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Tersinkron otomatis dengan data spasial WebGIS Kabupaten Pringsewu. Klik wilayah kecamatan untuk melihat detail.
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs border border-slate-200 bg-slate-50 hover:bg-slate-100 text-xs font-bold text-slate-700 cursor-pointer"
                                    @click="resetMap"
                                >
                                    <RotateCcw class="w-3.5 h-3.5" />
                                    <span>Reset Peta</span>
                                </button>
                            </div>

                            <div class="grid grid-cols-1 md:grid-cols-12">
                                <div class="md:col-span-8 relative h-[360px] bg-slate-100">
                                    <div ref="mapEl" class="w-full h-full z-0" />
                                    <div
                                        v-if="mapLoading"
                                        class="absolute inset-0 bg-white/80 flex items-center justify-center text-xs font-bold text-[#024425] z-10"
                                    >
                                        Memuat batas wilayah 9 kecamatan...
                                    </div>
                                    <!-- Map Legend -->
                                    <div class="absolute bottom-3 left-3 z-[400] bg-white/95 backdrop-blur-xs rounded-sm border border-slate-200 px-3 py-2 shadow-sm text-[10px] space-y-1">
                                        <div class="font-extrabold uppercase text-[#024425]">Legenda Stunting (%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#b91c1c]" /> Fokus Konvergensi (&ge; 15%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#ea580c]" /> Waspada (13,8% – 14,9%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#f59e0b]" /> Moderat (12,8% – 13,7%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#006c3a]" /> Terkendali (&lt; 12,8%)</div>
                                    </div>
                                </div>

                                <!-- District Detail Panel -->
                                <div class="md:col-span-4 border-t md:border-t-0 md:border-l border-slate-200 p-4 bg-slate-50/60 flex flex-col justify-between space-y-4">
                                    <div v-if="selectedDistrict" class="space-y-3">
                                        <div>
                                            <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                                Kecamatan Terpilih
                                            </span>
                                            <h4 class="text-base font-extrabold text-[#024425]">
                                                Kecamatan {{ selectedDistrict.name }}
                                            </h4>
                                            <span
                                                class="inline-block mt-1 px-2 py-0.5 rounded-xs border text-[10px] font-bold"
                                                :class="stuntingBadge(selectedDistrict.stunting_rate).cls"
                                            >
                                                {{ stuntingBadge(selectedDistrict.stunting_rate).label }}
                                            </span>
                                        </div>

                                        <div class="grid grid-cols-2 gap-2">
                                            <div class="bg-white rounded-sm border border-slate-200/80 p-2.5">
                                                <span class="block text-[10px] font-bold text-slate-400 uppercase">Prevalensi</span>
                                                <span class="text-base font-extrabold text-[#024425] tabular-nums">
                                                    {{ selectedDistrict.stunting_rate }}%
                                                </span>
                                            </div>
                                            <div class="bg-white rounded-sm border border-slate-200/80 p-2.5">
                                                <span class="block text-[10px] font-bold text-slate-400 uppercase">Pekon / Kel</span>
                                                <span class="text-base font-extrabold text-slate-800 tabular-nums">
                                                    {{ selectedDistrict.villages_count }}
                                                </span>
                                            </div>
                                        </div>

                                        <div class="bg-white rounded-sm border border-slate-200/80 p-2.5 text-xs space-y-1">
                                            <div class="flex justify-between">
                                                <span class="text-slate-500">Jumlah Penduduk</span>
                                                <strong class="text-slate-800 tabular-nums">
                                                    {{ selectedDistrict.population.toLocaleString('id-ID') }} jiwa
                                                </strong>
                                            </div>
                                            <div class="flex justify-between">
                                                <span class="text-slate-500">Angka Kemiskinan</span>
                                                <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.poverty_rate }}%</strong>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="space-y-1.5">
                                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">
                                            Pilih Cepat Kecamatan
                                        </span>
                                        <div class="flex flex-wrap gap-1">
                                            <button
                                                v-for="d in districts"
                                                :key="d.id"
                                                type="button"
                                                :class="[
                                                    selectedDistrict?.id === d.id
                                                        ? 'bg-[#024425] text-white'
                                                        : 'bg-white text-slate-700 hover:bg-emerald-50 border border-slate-200',
                                                    'px-2 py-1 rounded-xs text-[10px] font-bold cursor-pointer',
                                                ]"
                                                @click="selectedDistrict = d"
                                            >
                                                {{ d.name }}
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 2: 8 AKSI KONVERGENSI -->
                    <template v-else-if="activeSection === 'konvergensi'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5">
                            <h3 class="text-base font-extrabold text-[#024425]">
                                Pelaksanaan 8 Aksi Konvergensi Percepatan Penurunan Stunting
                            </h3>
                            <p class="text-xs sm:text-sm text-slate-600 mt-1">
                                Kerangka kerja terintegrasi Pemerintah Kabupaten Pringsewu untuk memastikan intervensi gizi spesifik dan sensitif tepat sasaran di seluruh 9 kecamatan.
                            </p>
                        </div>

                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                            <article
                                v-for="act in konvergensiActions"
                                :key="act.id"
                                class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-3 flex flex-col justify-between"
                            >
                                <div class="space-y-2">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="px-2.5 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold uppercase">
                                            Aksi {{ act.step_number }}
                                        </span>
                                        <span
                                            v-if="act.target_label"
                                            class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] text-[10px] font-bold"
                                        >
                                            {{ act.target_label }}
                                        </span>
                                    </div>
                                    <h4 class="text-sm font-extrabold text-slate-900 leading-snug">{{ act.title }}</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">{{ act.description }}</p>
                                </div>

                                <div class="space-y-2 pt-2 border-t border-slate-100">
                                    <div class="flex items-center justify-between text-[11px]">
                                        <span class="text-slate-500 font-semibold">Realisasi Pelaksanaan</span>
                                        <strong class="text-[#024425] tabular-nums">{{ act.progress_percent }}%</strong>
                                    </div>
                                    <div class="h-2 rounded-xs bg-slate-100 overflow-hidden">
                                        <div
                                            class="h-full rounded-xs bg-[#006c3a]"
                                            :style="{ width: `${act.progress_percent}%` }"
                                        />
                                    </div>
                                    <div class="flex items-center gap-1.5 text-[11px] text-slate-500 pt-0.5">
                                        <Building2 class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                        <span class="truncate">{{ act.lead_opd }}</span>
                                    </div>
                                </div>
                            </article>
                        </div>
                    </template>

                    <!-- TAB 3: FOKUS INTERVENSI (GIZI SPESIFIK & SENSITIF) -->
                    <template v-else-if="activeSection === 'intervensi'">
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                            <!-- Intervensi Gizi Spesifik -->
                            <div class="space-y-3">
                                <div class="rounded-md bg-[#024425] text-white px-4 py-3">
                                    <span class="text-[10px] font-extrabold uppercase tracking-wider text-emerald-300">
                                        Prioritas 1000 HPK
                                    </span>
                                    <h3 class="text-sm font-extrabold">Intervensi Gizi Spesifik</h3>
                                    <p class="text-[11px] text-emerald-100/90 mt-0.5">
                                        Menyasar penyebab langsung stunting (ibu hamil, menyusui, remaja putri &amp; balita).
                                    </p>
                                </div>
                                <div
                                    v-for="item in spesifikActions"
                                    :key="item.id"
                                    class="bg-white rounded-md border border-slate-200/90 p-4 space-y-2.5"
                                >
                                    <div class="flex items-start justify-between gap-2">
                                        <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ item.title }}</h4>
                                        <span class="text-xs font-extrabold text-[#006c3a] tabular-nums shrink-0">
                                            {{ item.progress_percent }}%
                                        </span>
                                    </div>
                                    <p class="text-xs text-slate-600 leading-relaxed">{{ item.description }}</p>
                                    <div class="h-1.5 rounded-xs bg-slate-100 overflow-hidden">
                                        <div class="h-full bg-[#006c3a]" :style="{ width: `${item.progress_percent}%` }" />
                                    </div>
                                    <div class="flex items-center justify-between text-[10px] text-slate-500">
                                        <span>{{ item.lead_opd }}</span>
                                        <span v-if="item.target_label" class="font-bold text-[#024425]">{{ item.target_label }}</span>
                                    </div>
                                </div>
                            </div>

                            <!-- Intervensi Gizi Sensitif -->
                            <div class="space-y-3">
                                <div class="rounded-md bg-[#0369a1] text-white px-4 py-3">
                                    <span class="text-[10px] font-extrabold uppercase tracking-wider text-sky-200">
                                        Lintas Sektor &amp; Lingkungan
                                    </span>
                                    <h3 class="text-sm font-extrabold">Intervensi Gizi Sensitif</h3>
                                    <p class="text-[11px] text-sky-100/90 mt-0.5">
                                        Menyasar penyebab tidak langsung (air bersih, sanitasi, Elsimil, UHC &amp; pangan keluarga).
                                    </p>
                                </div>
                                <div
                                    v-for="item in sensitifActions"
                                    :key="item.id"
                                    class="bg-white rounded-md border border-slate-200/90 p-4 space-y-2.5"
                                >
                                    <div class="flex items-start justify-between gap-2">
                                        <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ item.title }}</h4>
                                        <span class="text-xs font-extrabold text-[#0369a1] tabular-nums shrink-0">
                                            {{ item.progress_percent }}%
                                        </span>
                                    </div>
                                    <p class="text-xs text-slate-600 leading-relaxed">{{ item.description }}</p>
                                    <div class="h-1.5 rounded-xs bg-slate-100 overflow-hidden">
                                        <div class="h-full bg-[#0284c7]" :style="{ width: `${item.progress_percent}%` }" />
                                    </div>
                                    <div class="flex items-center justify-between text-[10px] text-slate-500">
                                        <span>{{ item.lead_opd }}</span>
                                        <span v-if="item.target_label" class="font-bold text-[#0369a1]">{{ item.target_label }}</span>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 4: LOKUS PEKON & DATA 9 KECAMATAN -->
                    <template v-else-if="activeSection === 'lokus'">
                        <div class="space-y-5">
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                                <div class="px-5 py-4 border-b border-slate-100">
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Sorotan Lokus Pekon Prioritas Penanganan Stunting
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Pekon sasaran prioritas intervensi konvergensi terpadu lintas OPD dan Dana Desa.
                                    </p>
                                </div>
                                <div class="divide-y divide-slate-100">
                                    <div
                                        v-for="lok in lokusActions"
                                        :key="lok.id"
                                        class="p-4 sm:px-5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70"
                                    >
                                        <div class="space-y-1">
                                            <div class="flex flex-wrap items-center gap-1.5">
                                                <span v-if="lok.district_name" class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">
                                                    Kec. {{ lok.district_name }}
                                                </span>
                                                <span v-if="lok.target_label" class="px-2 py-0.5 rounded-xs bg-amber-50 border border-amber-200 text-amber-900 text-[10px] font-bold">
                                                    {{ lok.target_label }}
                                                </span>
                                            </div>
                                            <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ lok.title }}</h4>
                                            <p class="text-xs text-slate-600">{{ lok.description }}</p>
                                        </div>
                                        <div class="shrink-0 text-left sm:text-right">
                                            <span class="block text-[10px] font-bold uppercase text-slate-400">Progres Intervensi</span>
                                            <span class="text-sm font-extrabold text-[#006c3a] tabular-nums">{{ lok.progress_percent }}%</span>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Tabel 9 Kecamatan -->
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                                <div class="px-5 py-4 border-b border-slate-100">
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Rekapitulasi Prevalensi Stunting per Kecamatan (Sinkron WebGIS)
                                    </h3>
                                </div>
                                <div class="overflow-x-auto">
                                    <table class="w-full text-left border-collapse">
                                        <thead>
                                            <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                                <th class="px-4 py-3">Kecamatan</th>
                                                <th class="px-4 py-3 text-center">Pekon/Kel</th>
                                                <th class="px-4 py-3 text-right">Penduduk</th>
                                                <th class="px-4 py-3 text-right">Prevalensi Stunting</th>
                                                <th class="px-4 py-3">Status Prioritas</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-slate-100 text-xs">
                                            <tr v-for="d in districts" :key="d.id" class="hover:bg-slate-50/70">
                                                <td class="px-4 py-2.5 font-bold text-slate-900">Kecamatan {{ d.name }}</td>
                                                <td class="px-4 py-2.5 text-center tabular-nums text-slate-600">{{ d.villages_count }}</td>
                                                <td class="px-4 py-2.5 text-right tabular-nums text-slate-600">
                                                    {{ d.population.toLocaleString('id-ID') }}
                                                </td>
                                                <td class="px-4 py-2.5 text-right font-extrabold text-[#024425] tabular-nums">
                                                    {{ d.stunting_rate }}%
                                                </td>
                                                <td class="px-4 py-2.5">
                                                    <span
                                                        class="px-2 py-0.5 rounded-xs border text-[10px] font-bold"
                                                        :class="stuntingBadge(d.stunting_rate).cls"
                                                    >
                                                        {{ stuntingBadge(d.stunting_rate).label }}
                                                    </span>
                                                </td>
                                            </tr>
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 5: BERITA & PUBLIKASI STUNTING -->
                    <template v-else>
                        <div class="space-y-4">
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Berita &amp; Publikasi Bidang Pembangunan Manusia (PPM)
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Liputan kegiatan Rembuk Stunting, konvergensi gizi, kesehatan masyarakat, dan pembangunan manusia Kabupaten Pringsewu.
                                    </p>
                                </div>
                                <Link
                                    href="/berita/bidang/ppm"
                                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shrink-0 self-start sm:self-center"
                                >
                                    <span>Lihat Semua Berita PPM</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </Link>
                            </div>

                            <div v-if="stuntingNews.length > 0" class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                                <Link
                                    v-for="n in stuntingNews"
                                    :key="n.id"
                                    :href="`/berita/${n.slug}`"
                                    class="group bg-white rounded-md border border-slate-200/90 overflow-hidden shadow-2xs hover:shadow-md transition-all flex flex-col"
                                >
                                    <div class="aspect-[16/9] bg-slate-100 overflow-hidden">
                                        <img
                                            v-if="n.featured_image"
                                            :src="n.featured_image"
                                            :alt="n.title"
                                            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                                        />
                                    </div>
                                    <div class="p-4 space-y-2 flex-1 flex flex-col justify-between">
                                        <div class="space-y-1.5">
                                            <span class="inline-flex items-center gap-1 text-[10px] font-bold text-[#006c3a]">
                                                <Calendar class="w-3 h-3" /> {{ formatDate(n.published_at) }}
                                            </span>
                                            <h4 class="text-sm font-extrabold text-slate-900 group-hover:text-[#024425] line-clamp-2">
                                                {{ n.title }}
                                            </h4>
                                            <p class="text-xs text-slate-600 line-clamp-2">{{ n.excerpt }}</p>
                                        </div>
                                        <span class="text-[11px] font-bold text-[#024425] pt-2">Baca Selengkapnya →</span>
                                    </div>
                                </Link>
                            </div>
                            <div v-else class="bg-white rounded-md border border-slate-200 p-8 text-center text-xs text-slate-500">
                                Belum ada berita Bidang PPM yang dipublikasikan.
                            </div>
                        </div>
                    </template>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>

<style scoped>
:deep(.osm-clean-tiles) {
    filter: grayscale(78%) brightness(1.06) contrast(0.92);
}
</style>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Home,
    ChevronRight,
    Users,
    TrendingDown,
    Layers,
    Database,
    ShieldCheck,
    Newspaper,
    Building2,
    RotateCcw,
    ArrowRight,
    Calendar,
    Briefcase,
    Wrench,
    Handshake,
} from 'lucide-vue-next';

interface PovertyTrendItem {
    id: string;
    year: number;
    poverty_rate: number;
    poor_population_thousands: number;
    poverty_line_idr: number;
    depth_index_p1: number;
    severity_index_p2: number;
    target_rate: number;
    notes: string | null;
}

interface PovertyProgramItem {
    id: string;
    pillar: 'perlindungan_sosial' | 'pemberdayaan_ekonomi' | 'infrastruktur_dasar' | 'kolaborasi_tkpkd' | string;
    title: string;
    accent_color: string;
    target_group: string;
    progress_percent: number;
    lead_opd: string;
    summary: string;
    sort_order: number;
}

interface GisDistrictItem {
    id: string;
    name: string;
    population: number;
    villages_count: number;
    poverty_rate: number;
    stunting_rate: number;
    data_year: number;
}

interface PovertyNewsItem {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    featured_image: string | null;
    published_at: string;
}

interface Props {
    trends: PovertyTrendItem[];
    programs: PovertyProgramItem[];
    districts: GisDistrictItem[];
    povertyNews: PovertyNewsItem[];
}

const props = defineProps<Props>();

type SectionTab = 'ringkasan' | 'program' | 'basisdata' | 'monev' | 'berita';
const activeSection = ref<SectionTab>('ringkasan');
const activePillar = ref<string>('all');

const sectionMenus: { key: SectionTab; label: string; icon: typeof Users }[] = [
    { key: 'ringkasan', label: 'Ringkasan & Peta Sebaran', icon: TrendingDown },
    { key: 'program', label: 'Program & Strategi TKPKD', icon: Layers },
    { key: 'basisdata', label: 'Basis Data BPS & Kecamatan', icon: Database },
    { key: 'monev', label: 'Monitoring & Evaluasi', icon: ShieldCheck },
    { key: 'berita', label: 'Berita & Publikasi', icon: Newspaper },
];

const pillarMeta: Record<string, { label: string; color: string; icon: typeof Users }> = {
    perlindungan_sosial: { label: 'Perlindungan Sosial', color: '#b45309', icon: ShieldCheck },
    pemberdayaan_ekonomi: { label: 'Pemberdayaan Ekonomi', color: '#006c3a', icon: Briefcase },
    infrastruktur_dasar: { label: 'Infrastruktur Dasar', color: '#0369a1', icon: Wrench },
    kolaborasi_tkpkd: { label: 'Kolaborasi & Kemitraan', color: '#024425', icon: Handshake },
};

const latestTrend = computed(() => props.trends[props.trends.length - 1] ?? null);
const firstTrend = computed(() => props.trends[0] ?? null);

const totalDrop = computed(() => {
    if (!firstTrend.value || !latestTrend.value) return '0,00';
    return (firstTrend.value.poverty_rate - latestTrend.value.poverty_rate).toFixed(2).replace('.', ',');
});

const filteredPrograms = computed(() => {
    if (activePillar.value === 'all') return props.programs;
    return props.programs.filter((p) => p.pillar === activePillar.value);
});

const formatRupiah = (val: number) =>
    new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(val);

// --- SVG TREND CHART (P0 % vs Target %) ---
const hoveredIdx = ref<number | null>(null);
const chartW = 640;
const chartH = 225;
const padL = 44;
const padR = 24;
const padT = 22;
const padB = 34;

const maxRate = computed(() => {
    const vals = props.trends.flatMap((t) => [t.poverty_rate, t.target_rate]);
    return Math.ceil(Math.max(12, ...vals) / 2) * 2;
});

const chartPoints = computed(() => {
    const list = props.trends;
    if (list.length === 0) return [];
    const innerW = chartW - padL - padR;
    const innerH = chartH - padT - padB;
    const stepX = list.length > 1 ? innerW / (list.length - 1) : 0;

    return list.map((t, i) => {
        const x = list.length > 1 ? padL + i * stepX : padL + innerW / 2;
        const yFor = (v: number) => padT + innerH * (1 - v / maxRate.value);
        return {
            ...t,
            x,
            yRate: yFor(t.poverty_rate),
            yTarget: yFor(t.target_rate),
        };
    });
});

const rateLine = computed(() =>
    chartPoints.value.map((p) => `${p.x.toFixed(1)},${p.yRate.toFixed(1)}`).join(' ')
);
const targetLine = computed(() =>
    chartPoints.value.map((p) => `${p.x.toFixed(1)},${p.yTarget.toFixed(1)}`).join(' ')
);
const rateArea = computed(() => {
    const pts = chartPoints.value;
    if (pts.length === 0) return '';
    const baseY = chartH - padB;
    const linePart = pts.map((p) => `${p.x.toFixed(1)},${p.yRate.toFixed(1)}`).join(' L ');
    return `M ${pts[0].x.toFixed(1)},${baseY} L ${linePart} L ${pts[pts.length - 1].x.toFixed(1)},${baseY} Z`;
});

const yTicks = computed(() => {
    const m = maxRate.value;
    const innerH = chartH - padT - padB;
    return [0, 0.25, 0.5, 0.75, 1].map((f) => ({
        val: (m * f).toFixed(0),
        y: padT + innerH * (1 - f),
    }));
});

// --- LIVE LEAFLET CHOROPLETH MAP SEBARAN KEMISKINAN 9 KECAMATAN ---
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

const povertyColor = (rate: number): string => {
    if (rate >= 10.5) return '#b91c1c';
    if (rate >= 9.2) return '#ea580c';
    if (rate >= 8.2) return '#f59e0b';
    return '#006c3a';
};

const povertyBadge = (rate: number) => {
    if (rate >= 10.5) return { label: 'Prioritas Tinggi', cls: 'bg-rose-50 text-rose-800 border-rose-200' };
    if (rate >= 9.2) return { label: 'Sedang-Tinggi', cls: 'bg-orange-50 text-orange-800 border-orange-200' };
    if (rate >= 8.2) return { label: 'Moderat', cls: 'bg-amber-50 text-amber-800 border-amber-200' };
    return { label: 'Relatif Rendah', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' };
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
                        fillColor: d ? povertyColor(d.poverty_rate) : '#94a3b8',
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
                            `<strong>Kec. ${d.name}</strong><br/>Tingkat Kemiskinan: <strong>${d.poverty_rate}%</strong>`,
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
        // fallback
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
    if (activeSection.value === 'ringkasan') initMap();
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
        <title>Penanggulangan Kemiskinan (TKPKD) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Data dan strategi penanggulangan kemiskinan Kabupaten Pringsewu: persentase penduduk miskin (P0), indeks kedalaman (P1) & keparahan (P2), garis kemiskinan BPS, peta 9 kecamatan, dan program TKPKD."
        />
        <meta property="og:title" content="Penanggulangan Kemiskinan - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pemantauan capaian penurunan kemiskinan, peta sebaran 9 kecamatan, basis data DTKS/P3KE, dan 4 pilar strategi TKPKD Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Penanggulangan Kemiskinan">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Penanggulangan Kemiskinan</span>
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
                            <Users class="w-3.5 h-3.5" />
                            <span>TKPKD &amp; Penghapusan Kemiskinan Ekstrem</span>
                        </span>
                        <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-bold text-[#024425]">
                            Turun {{ totalDrop }}% sejak {{ firstTrend?.year ?? 2021 }}
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Upaya Penanggulangan Kemiskinan Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Dashboard pemantauan Tim Koordinasi Penanggulangan Kemiskinan Daerah (TKPKD) Kabupaten Pringsewu berbasis rilis BPS, P3KE/DTKS, peta kantong kemiskinan 9 kecamatan, dan 4 pilar intervensi lintas perangkat daerah.
                    </p>
                </div>

                <!-- 4 KPI Cards -->
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 shrink-0">
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">
                            Kemiskinan {{ latestTrend?.year ?? 2025 }}
                        </span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">
                            {{ latestTrend?.poverty_rate ?? 0 }}%
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Penduduk Miskin</span>
                        <span class="block text-lg font-extrabold text-[#006c3a] tabular-nums">
                            {{ latestTrend?.poor_population_thousands ?? 0 }} rb
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Indeks P1 / P2</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">
                            {{ latestTrend?.depth_index_p1 ?? 0 }} / {{ latestTrend?.severity_index_p2 ?? 0 }}
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Garis Kemiskinan</span>
                        <span class="block text-sm font-extrabold text-amber-800 tabular-nums mt-0.5">
                            {{ formatRupiah(latestTrend?.poverty_line_idr ?? 0) }}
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
                            Menu Kemiskinan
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
                        <span class="text-[11px] font-bold uppercase tracking-wider text-emerald-300">
                            Layanan Terpadu Warga Rentan
                        </span>
                        <p class="text-xs text-emerald-50/90 leading-relaxed">
                            Pemkab Pringsewu mengoperasikan <strong>SLRT Bersahaja</strong> dan pemutakhiran data P3KE/DTKS agar bantuan sosial tepat sasaran.
                        </p>
                        <Link
                            href="/layanan"
                            class="inline-flex items-center gap-1.5 text-xs font-bold text-emerald-300 hover:text-white pt-1"
                        >
                            <span>Layanan &amp; Aspirasi Publik</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </aside>

                <!-- Main Content -->
                <div class="lg:col-span-9 space-y-6">
                    <!-- TAB 1: RINGKASAN, GRAFIK TREN & PETA SEBARAN -->
                    <template v-if="activeSection === 'ringkasan'">
                        <!-- Grafik Tren Penurunan Kemiskinan -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 pb-2 border-b border-slate-100">
                                <div>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Tren Penurunan Persentase Penduduk Miskin (P0) Kabupaten Pringsewu
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Perbandingan realisasi persentase kemiskinan BPS terhadap target daerah (%).
                                    </p>
                                </div>
                                <div class="flex items-center gap-3 text-[11px] font-bold">
                                    <span class="inline-flex items-center gap-1.5 text-[#024425]">
                                        <span class="w-2.5 h-2.5 rounded-full bg-[#024425]" /> Realisasi P0 (%)
                                    </span>
                                    <span class="inline-flex items-center gap-1.5 text-amber-600">
                                        <span class="w-3 h-0.5 bg-amber-500" /> Target Daerah
                                    </span>
                                </div>
                            </div>

                            <div class="w-full overflow-x-auto">
                                <svg
                                    :viewBox="`0 0 ${chartW} ${chartH}`"
                                    class="w-full min-w-[460px] h-auto select-none"
                                    role="img"
                                    aria-label="Grafik Tren Kemiskinan Kabupaten Pringsewu"
                                >
                                    <defs>
                                        <linearGradient id="povertyAreaGrad" x1="0" y1="0" x2="0" y2="1">
                                            <stop offset="0%" stop-color="#024425" stop-opacity="0.22" />
                                            <stop offset="100%" stop-color="#024425" stop-opacity="0.01" />
                                        </linearGradient>
                                    </defs>

                                    <g v-for="t in yTicks" :key="t.val">
                                        <line :x1="padL" :y1="t.y" :x2="chartW - padR" :y2="t.y" stroke="#e2e8f0" stroke-dasharray="3,3" />
                                        <text :x="padL - 8" :y="t.y + 4" text-anchor="end" class="fill-slate-400 text-[10px] font-semibold">
                                            {{ t.val }}%
                                        </text>
                                    </g>

                                    <path v-if="rateArea" :d="rateArea" fill="url(#povertyAreaGrad)" />
                                    <polyline v-if="targetLine" :points="targetLine" fill="none" stroke="#d97706" stroke-width="2" stroke-dasharray="5,4" />
                                    <polyline v-if="rateLine" :points="rateLine" fill="none" stroke="#024425" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />

                                    <g
                                        v-for="(pt, idx) in chartPoints"
                                        :key="pt.id"
                                        class="cursor-pointer"
                                        @mouseenter="hoveredIdx = idx"
                                        @mouseleave="hoveredIdx = null"
                                    >
                                        <circle :cx="pt.x" :cy="pt.yRate" :r="hoveredIdx === idx ? 6.5 : 4.5" fill="#024425" stroke="#ffffff" stroke-width="2" />
                                        <text :x="pt.x" :y="pt.yRate - 10" text-anchor="middle" class="fill-[#024425] text-[10px] font-extrabold">
                                            {{ pt.poverty_rate }}%
                                        </text>
                                        <text :x="pt.x" :y="chartH - 10" text-anchor="middle" class="fill-slate-600 text-[11px] font-bold">
                                            {{ pt.year }}
                                        </text>
                                    </g>
                                </svg>
                            </div>

                            <div
                                v-if="hoveredIdx !== null ? chartPoints[hoveredIdx]?.notes : latestTrend?.notes"
                                class="rounded-sm bg-emerald-50/70 border border-emerald-200/80 px-3.5 py-2 text-xs text-[#024425] font-medium"
                            >
                                <strong>Tahun {{ hoveredIdx !== null ? chartPoints[hoveredIdx]?.year : latestTrend?.year }}:</strong>
                                {{ hoveredIdx !== null ? chartPoints[hoveredIdx]?.notes : latestTrend?.notes }}
                            </div>
                        </div>

                        <!-- Live Choropleth Map Kemiskinan 9 Kecamatan -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                            <div class="px-5 py-4 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                                <div>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Peta Spasial Tingkat Kemiskinan 9 Kecamatan
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Tersinkron otomatis dengan data spasial WebGIS Kabupaten Pringsewu. Klik wilayah kecamatan untuk detail.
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
                                    <div v-if="mapLoading" class="absolute inset-0 bg-white/80 flex items-center justify-center text-xs font-bold text-[#024425] z-10">
                                        Memuat batas wilayah 9 kecamatan...
                                    </div>
                                    <div class="absolute bottom-3 left-3 z-[400] bg-white/95 backdrop-blur-xs rounded-sm border border-slate-200 px-3 py-2 shadow-sm text-[10px] space-y-1">
                                        <div class="font-extrabold uppercase text-[#024425]">Legenda Kemiskinan (%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#b91c1c]" /> Prioritas Tinggi (&ge; 10,5%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#ea580c]" /> Sedang-Tinggi (9,2% – 10,4%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#f59e0b]" /> Moderat (8,2% – 9,1%)</div>
                                        <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-xs bg-[#006c3a]" /> Relatif Rendah (&lt; 8,2%)</div>
                                    </div>
                                </div>

                                <div class="md:col-span-4 border-t md:border-t-0 md:border-l border-slate-200 p-4 bg-slate-50/60 flex flex-col justify-between space-y-4">
                                    <div v-if="selectedDistrict" class="space-y-3">
                                        <div>
                                            <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">Kecamatan Terpilih</span>
                                            <h4 class="text-base font-extrabold text-[#024425]">Kecamatan {{ selectedDistrict.name }}</h4>
                                            <span class="inline-block mt-1 px-2 py-0.5 rounded-xs border text-[10px] font-bold" :class="povertyBadge(selectedDistrict.poverty_rate).cls">
                                                {{ povertyBadge(selectedDistrict.poverty_rate).label }}
                                            </span>
                                        </div>

                                        <div class="grid grid-cols-2 gap-2">
                                            <div class="bg-white rounded-sm border border-slate-200/80 p-2.5">
                                                <span class="block text-[10px] font-bold text-slate-400 uppercase">Kemiskinan</span>
                                                <span class="text-base font-extrabold text-[#024425] tabular-nums">{{ selectedDistrict.poverty_rate }}%</span>
                                            </div>
                                            <div class="bg-white rounded-sm border border-slate-200/80 p-2.5">
                                                <span class="block text-[10px] font-bold text-slate-400 uppercase">Pekon / Kel</span>
                                                <span class="text-base font-extrabold text-slate-800 tabular-nums">{{ selectedDistrict.villages_count }}</span>
                                            </div>
                                        </div>

                                        <div class="bg-white rounded-sm border border-slate-200/80 p-2.5 text-xs space-y-1">
                                            <div class="flex justify-between">
                                                <span class="text-slate-500">Jumlah Penduduk</span>
                                                <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.population.toLocaleString('id-ID') }} jiwa</strong>
                                            </div>
                                            <div class="flex justify-between">
                                                <span class="text-slate-500">Prevalensi Stunting</span>
                                                <strong class="text-slate-800 tabular-nums">{{ selectedDistrict.stunting_rate }}%</strong>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="space-y-1.5">
                                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Pilih Cepat Kecamatan</span>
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

                    <!-- TAB 2: PROGRAM & STRATEGI TKPKD -->
                    <template v-else-if="activeSection === 'program'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 flex flex-wrap items-center gap-1.5">
                            <button
                                type="button"
                                :class="[activePillar === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer']"
                                @click="activePillar = 'all'"
                            >
                                Semua Pilar ({{ programs.length }})
                            </button>
                            <button
                                v-for="(meta, key) in pillarMeta"
                                :key="key"
                                type="button"
                                :class="[activePillar === key ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer']"
                                @click="activePillar = key"
                            >
                                {{ meta.label }}
                            </button>
                        </div>

                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                            <article
                                v-for="prog in filteredPrograms"
                                :key="prog.id"
                                class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col justify-between"
                                :style="{ borderTopWidth: '3px', borderTopColor: prog.accent_color || '#024425' }"
                            >
                                <div class="p-4 space-y-2.5">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-[10px] font-extrabold uppercase tracking-wider" :style="{ color: prog.accent_color || '#024425' }">
                                            {{ pillarMeta[prog.pillar]?.label || prog.pillar }}
                                        </span>
                                        <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] text-[10px] font-extrabold tabular-nums">
                                            {{ prog.progress_percent }}%
                                        </span>
                                    </div>
                                    <h4 class="text-sm font-extrabold text-slate-900">{{ prog.title }}</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">{{ prog.summary }}</p>
                                </div>

                                <div class="px-4 pb-4 space-y-2 pt-2 border-t border-slate-100">
                                    <div class="h-2 rounded-xs bg-slate-100 overflow-hidden">
                                        <div class="h-full rounded-xs" :style="{ width: `${prog.progress_percent}%`, backgroundColor: prog.accent_color || '#006c3a' }" />
                                    </div>
                                    <div class="flex flex-wrap items-center justify-between gap-1 text-[10px] text-slate-500">
                                        <span class="inline-flex items-center gap-1 font-semibold">
                                            <Building2 class="w-3 h-3 text-[#006c3a]" /> {{ prog.lead_opd }}
                                        </span>
                                        <span v-if="prog.target_group" class="font-bold text-slate-700">{{ prog.target_group }}</span>
                                    </div>
                                </div>
                            </article>
                        </div>
                    </template>

                    <!-- TAB 3: BASIS DATA BPS & 9 KECAMATAN -->
                    <template v-else-if="activeSection === 'basisdata'">
                        <div class="space-y-5">
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                                <div class="px-5 py-4 border-b border-slate-100">
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Series Indikator Kemiskinan BPS Kabupaten Pringsewu
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Persentase penduduk miskin (P0), jumlah penduduk miskin, garis kemiskinan per kapita/bulan, indeks kedalaman (P1), dan keparahan (P2).
                                    </p>
                                </div>
                                <div class="overflow-x-auto">
                                    <table class="w-full text-left border-collapse">
                                        <thead>
                                            <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                                <th class="px-4 py-3">Tahun</th>
                                                <th class="px-4 py-3 text-right">P0 (%)</th>
                                                <th class="px-4 py-3 text-right">Penduduk Miskin</th>
                                                <th class="px-4 py-3 text-right">Garis Kemiskinan</th>
                                                <th class="px-4 py-3 text-right">Indeks P1</th>
                                                <th class="px-4 py-3 text-right">Indeks P2</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-slate-100 text-xs">
                                            <tr v-for="t in trends" :key="t.id" class="hover:bg-slate-50/70">
                                                <td class="px-4 py-2.5 font-extrabold text-[#024425] tabular-nums">{{ t.year }}</td>
                                                <td class="px-4 py-2.5 text-right font-extrabold text-slate-900 tabular-nums">{{ t.poverty_rate }}%</td>
                                                <td class="px-4 py-2.5 text-right tabular-nums text-slate-700">{{ t.poor_population_thousands }} rb jiwa</td>
                                                <td class="px-4 py-2.5 text-right tabular-nums text-slate-700">{{ formatRupiah(t.poverty_line_idr) }}</td>
                                                <td class="px-4 py-2.5 text-right tabular-nums text-slate-700">{{ t.depth_index_p1 }}</td>
                                                <td class="px-4 py-2.5 text-right tabular-nums font-bold text-[#006c3a]">{{ t.severity_index_p2 }}</td>
                                            </tr>
                                        </tbody>
                                    </table>
                                </div>
                            </div>

                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                                <div class="px-5 py-4 border-b border-slate-100">
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Rekapitulasi Tingkat Kemiskinan 9 Kecamatan (Sinkron WebGIS)
                                    </h3>
                                </div>
                                <div class="overflow-x-auto">
                                    <table class="w-full text-left border-collapse">
                                        <thead>
                                            <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                                <th class="px-4 py-3">Kecamatan</th>
                                                <th class="px-4 py-3 text-center">Pekon/Kel</th>
                                                <th class="px-4 py-3 text-right">Penduduk</th>
                                                <th class="px-4 py-3 text-right">Kemiskinan (%)</th>
                                                <th class="px-4 py-3">Kategori Prioritas</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-slate-100 text-xs">
                                            <tr v-for="d in districts" :key="d.id" class="hover:bg-slate-50/70">
                                                <td class="px-4 py-2.5 font-bold text-slate-900">Kecamatan {{ d.name }}</td>
                                                <td class="px-4 py-2.5 text-center tabular-nums text-slate-600">{{ d.villages_count }}</td>
                                                <td class="px-4 py-2.5 text-right tabular-nums text-slate-600">{{ d.population.toLocaleString('id-ID') }}</td>
                                                <td class="px-4 py-2.5 text-right font-extrabold text-[#024425] tabular-nums">{{ d.poverty_rate }}%</td>
                                                <td class="px-4 py-2.5">
                                                    <span class="px-2 py-0.5 rounded-xs border text-[10px] font-bold" :class="povertyBadge(d.poverty_rate).cls">
                                                        {{ povertyBadge(d.poverty_rate).label }}
                                                    </span>
                                                </td>
                                            </tr>
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 4: MONITORING & EVALUASI TKPKD -->
                    <template v-else-if="activeSection === 'monev'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                            <div>
                                <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                    3 Strategi Nasional &amp; Daerah Penghapusan Kemiskinan Ekstrem
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold text-[#024425] mt-0.5">
                                    Kerangka Monitoring &amp; Evaluasi TKPKD Kabupaten Pringsewu
                                </h3>
                            </div>

                            <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                                <div class="rounded-md border border-slate-200 bg-slate-50/60 p-4 space-y-1.5 border-t-2 border-t-[#b45309]">
                                    <span class="text-[10px] font-extrabold uppercase text-amber-800">Strategi 1</span>
                                    <h4 class="text-sm font-extrabold text-slate-900">Pengurangan Beban Pengeluaran</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">
                                        Penyaluran bansos tepat sasaran (PKH, BPNT, BLT Dana Desa), subsidi kesehatan UHC, dan bantuan pendidikan keluarga Desil 1–2.
                                    </p>
                                </div>
                                <div class="rounded-md border border-slate-200 bg-slate-50/60 p-4 space-y-1.5 border-t-2 border-t-[#006c3a]">
                                    <span class="text-[10px] font-extrabold uppercase text-[#006c3a]">Strategi 2</span>
                                    <h4 class="text-sm font-extrabold text-slate-900">Peningkatan Pendapatan Masyarakat</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">
                                        Pemberdayaan UMKM, bantuan sarana produksi pertanian &amp; perikanan air tawar, pelatihan BLK, serta padat karya tunai pekon.
                                    </p>
                                </div>
                                <div class="rounded-md border border-slate-200 bg-slate-50/60 p-4 space-y-1.5 border-t-2 border-t-[#0369a1]">
                                    <span class="text-[10px] font-extrabold uppercase text-[#0369a1]">Strategi 3</span>
                                    <h4 class="text-sm font-extrabold text-slate-900">Pengurangan Kantong Kemiskinan</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">
                                        Pembangunan jalan penghubung sentra ekonomi, bedah RTLH, sanitasi layak, dan air bersih pada kecamatan prioritas.
                                    </p>
                                </div>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 5: BERITA & PUBLIKASI -->
                    <template v-else>
                        <div class="space-y-4">
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Berita &amp; Publikasi Penanggulangan Kemiskinan
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Liputan kegiatan TKPKD, verifikasi P3KE/DTKS, pemberdayaan ekonomi, dan perlindungan sosial Kabupaten Pringsewu.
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

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                                <Link
                                    v-for="n in povertyNews"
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

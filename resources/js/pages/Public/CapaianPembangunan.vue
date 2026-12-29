<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    TrendingUp,
    TrendingDown,
    BarChart3,
    LineChart,
    Building2,
    Users,
    Briefcase,
    Leaf,
    Target,
    Info,
    ArrowUpRight,
    Layers,
} from 'lucide-vue-next';

interface AchievementItem {
    id: string;
    section: 'makro' | 'infrastruktur' | 'sosial' | 'ekonomi' | 'lingkungan' | string;
    code: string;
    title: string;
    value_display: string;
    numeric_value: number;
    unit: string;
    delta_label: string | null;
    target_label: string | null;
    progress_percent: number;
    status_tone: 'positive' | 'warning' | 'neutral' | string;
    year: number;
    notes: string | null;
    sort_order: number;
}

interface TrendPoint {
    id: string;
    indicator_code: string;
    indicator_name: string;
    unit: string;
    year: number;
    realization: number;
    target: number;
}

interface Props {
    indicators: AchievementItem[];
    trends: TrendPoint[];
}

const props = defineProps<Props>();

const makroItems = computed(() => props.indicators.filter((i) => i.section === 'makro'));
const latestYear = computed(() => {
    const years = props.indicators.map((i) => i.year).filter(Boolean);
    return years.length > 0 ? Math.max(...years) : 2025;
});

const sectoralClusters = computed(() => [
    {
        key: 'infrastruktur',
        title: 'Infrastruktur Daerah',
        subtitle: 'Konektivitas jalan, air minum layak, dan sanitasi dasar',
        icon: Building2,
        items: props.indicators.filter((i) => i.section === 'infrastruktur'),
    },
    {
        key: 'sosial',
        title: 'Sosial & Pembangunan SDM',
        subtitle: 'Penurunan stunting, pendidikan, dan derajat kesehatan',
        icon: Users,
        items: props.indicators.filter((i) => i.section === 'sosial'),
    },
    {
        key: 'ekonomi',
        title: 'Ekonomi Daerah & UMKM',
        subtitle: 'Pertumbuhan usaha lokal, ketenagakerjaan, dan investasi',
        icon: Briefcase,
        items: props.indicators.filter((i) => i.section === 'ekonomi'),
    },
    {
        key: 'lingkungan',
        title: 'Lingkungan Hidup & Tata Ruang',
        subtitle: 'Kualitas lingkungan, ruang terbuka hijau, dan persampahan',
        icon: Leaf,
        items: props.indicators.filter((i) => i.section === 'lingkungan'),
    },
]);

// --- INTERACTIVE MULTI-INDICATOR TREND CHART ---
const availableSeries = computed(() => {
    const map = new Map<string, { code: string; name: string; unit: string; points: TrendPoint[] }>();
    for (const pt of props.trends) {
        if (!map.has(pt.indicator_code)) {
            map.set(pt.indicator_code, {
                code: pt.indicator_code,
                name: pt.indicator_name,
                unit: pt.unit,
                points: [],
            });
        }
        map.get(pt.indicator_code)!.points.push(pt);
    }
    for (const entry of map.values()) {
        entry.points.sort((a, b) => a.year - b.year);
    }
    return Array.from(map.values());
});

const activeSeriesCode = ref(availableSeries.value[0]?.code ?? 'LPE');
const chartMode = ref<'line' | 'bar'>('line');
const hoveredIndex = ref<number | null>(null);
const activeSectorFilter = ref<string>('all');

const activeSeries = computed(() => {
    return (
        availableSeries.value.find((s) => s.code === activeSeriesCode.value) ??
        availableSeries.value[0] ??
        null
    );
});

const hasTrendForCode = (code: string) => availableSeries.value.some((s) => s.code === code);

const selectSeriesFromCard = (code: string) => {
    if (!hasTrendForCode(code)) return;
    activeSeriesCode.value = code;
    hoveredIndex.value = null;
    const el = document.getElementById('grafik-tren-section');
    el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
};

// SVG Geometry (viewBox 760 x 300)
const W = 760;
const H = 300;
const PAD = { top: 28, right: 34, bottom: 42, left: 54 };

const chartGeometry = computed(() => {
    const pts = activeSeries.value?.points ?? [];
    if (pts.length === 0) {
        return {
            minY: 0,
            maxY: 10,
            gridLines: [] as { y: number; label: string }[],
            coords: [] as {
                x: number;
                yReal: number;
                yTarget: number;
                point: TrendPoint;
            }[],
            realLinePath: '',
            realAreaPath: '',
            targetLinePath: '',
        };
    }

    const allVals = pts.flatMap((p) => [p.realization, p.target]);
    const rawMin = Math.min(...allVals);
    const rawMax = Math.max(...allVals);
    const span = Math.max(rawMax - rawMin, 0.5);
    const minY = Math.max(0, Math.floor((rawMin - span * 0.25) * 10) / 10);
    const maxY = Math.ceil((rawMax + span * 0.22) * 10) / 10;
    const plotW = W - PAD.left - PAD.right;
    const plotH = H - PAD.top - PAD.bottom;

    const toY = (v: number) => PAD.top + plotH - ((v - minY) / Math.max(maxY - minY, 0.001)) * plotH;
    const toX = (idx: number) => {
        if (pts.length === 1) return PAD.left + plotW / 2;
        return PAD.left + (idx / (pts.length - 1)) * plotW;
    };

    const gridSteps = 4;
    const gridLines = Array.from({ length: gridSteps + 1 }, (_, i) => {
        const val = minY + ((maxY - minY) * i) / gridSteps;
        return {
            y: toY(val),
            label: val.toFixed(val >= 20 ? 1 : 2).replace('.', ','),
        };
    });

    const coords = pts.map((point, idx) => ({
        x: toX(idx),
        yReal: toY(point.realization),
        yTarget: toY(point.target),
        point,
    }));

    const buildSmoothPath = (xy: { x: number; y: number }[]) => {
        if (xy.length === 0) return '';
        if (xy.length === 1) return `M ${xy[0].x} ${xy[0].y}`;
        let d = `M ${xy[0].x} ${xy[0].y}`;
        for (let i = 0; i < xy.length - 1; i++) {
            const p0 = xy[i];
            const p1 = xy[i + 1];
            const cx = (p0.x + p1.x) / 2;
            d += ` C ${cx} ${p0.y}, ${cx} ${p1.y}, ${p1.x} ${p1.y}`;
        }
        return d;
    };

    const realXY = coords.map((c) => ({ x: c.x, y: c.yReal }));
    const targetXY = coords.map((c) => ({ x: c.x, y: c.yTarget }));

    const realLinePath = buildSmoothPath(realXY);
    const baselineY = PAD.top + plotH;
    const realAreaPath =
        coords.length > 0
            ? `${realLinePath} L ${coords[coords.length - 1].x} ${baselineY} L ${coords[0].x} ${baselineY} Z`
            : '';
    const targetLinePath = buildSmoothPath(targetXY);

    return {
        minY,
        maxY,
        gridLines,
        coords,
        realLinePath,
        realAreaPath,
        targetLinePath,
    };
});

const activePointDetail = computed(() => {
    const coords = chartGeometry.value.coords;
    if (coords.length === 0) return null;
    const idx = hoveredIndex.value !== null && coords[hoveredIndex.value] ? hoveredIndex.value : coords.length - 1;
    return coords[idx];
});

const formatNum = (n: number): string => {
    const str = Number.isInteger(n) ? n.toString() : n.toFixed(2).replace(/0$/, '');
    return str.replace('.', ',');
};

const filteredTableIndicators = computed(() => {
    if (activeSectorFilter.value === 'all') return props.indicators;
    return props.indicators.filter((i) => i.section === activeSectorFilter.value);
});

const sectionBadgeLabel = (sec: string): string => {
    const map: Record<string, string> = {
        makro: 'Indikator Makro',
        infrastruktur: 'Infrastruktur',
        sosial: 'Sosial & SDM',
        ekonomi: 'Ekonomi Daerah',
        lingkungan: 'Lingkungan Hidup',
    };
    return map[sec] || sec;
};
</script>

<template>
    <Head>
        <title>Capaian Pembangunan Daerah - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Ringkasan indikator kinerja makro, grafik tren pertumbuhan ekonomi, IPM, kemiskinan, dan capaian sektoral pembangunan Kabupaten Pringsewu."
        />
        <meta property="og:title" content="Capaian Pembangunan Daerah - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pantau indikator makro dan capaian strategis pembangunan Kabupaten Pringsewu secara transparan dan interaktif."
        />
    </Head>

    <PublicLayout title="Capaian Pembangunan Daerah">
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
                        Capaian Pembangunan
                    </span>
                </nav>
            </div>
        </div>

        <!-- Editorial Header with Soft Tapis Pringsewu Texture -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-14">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2.5 max-w-3xl">
                    <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                        <span class="w-5 h-[2px] bg-[#006c3a]" aria-hidden="true" />
                        <span>Dashboard Kinerja Pembangunan • Tahun {{ latestYear }}</span>
                    </span>
                    <h1 class="text-2xl sm:text-3xl lg:text-4xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Capaian Pembangunan Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Ringkasan indikator kinerja makro, tren multi-tahun, serta realisasi pembangunan sektoral yang dikelola secara transparan oleh BAPPERIDA Kabupaten Pringsewu.
                    </p>
                </div>

                <div class="flex flex-wrap items-center gap-2.5 shrink-0">
                    <a
                        href="#grafik-tren-section"
                        class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors shadow-xs"
                    >
                        <LineChart class="w-4 h-4" />
                        <span>Eksplorasi Grafik Tren</span>
                    </a>
                    <a
                        href="#tabel-data-lengkap"
                        class="inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-white hover:bg-emerald-50 border border-slate-300 text-[#024425] text-xs font-bold transition-colors"
                    >
                        <Layers class="w-4 h-4 text-[#006c3a]" />
                        <span>Tabel Data Lengkap</span>
                    </a>
                </div>
            </div>
        </section>

        <!-- MAIN DASHBOARD BODY -->
        <div class="bg-[#F8FAFC] py-10 sm:py-12 space-y-12">
            <!-- 1. INDIKATOR MAKRO PEMBANGUNAN DAERAH (6 CARDS) -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 space-y-5">
                <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-2">
                    <div>
                        <h2 class="text-lg sm:text-xl font-extrabold text-[#024425] tracking-tight">
                            Indikator Makro Pembangunan Daerah
                        </h2>
                        <p class="text-xs text-slate-500 mt-0.5">
                            Klik kartu indikator bertanda <span class="font-bold text-[#006c3a]">Grafik Tersedia</span> untuk melihat tren tahunannya di bawah.
                        </p>
                    </div>
                    <span class="text-[11px] font-semibold text-slate-500">
                        Sumber: BPS &amp; BAPPERIDA Kabupaten Pringsewu
                    </span>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4 sm:gap-5">
                    <article
                        v-for="item in makroItems"
                        :key="item.id"
                        :class="[
                            hasTrendForCode(item.code)
                                ? 'cursor-pointer hover:border-[#006c3a]/60 hover:shadow-md hover:-translate-y-0.5'
                                : 'hover:border-slate-300',
                            activeSeriesCode === item.code
                                ? 'border-[#006c3a] ring-2 ring-[#006c3a]/15'
                                : 'border-slate-200/90',
                            'bg-white rounded-md border p-5 shadow-2xs transition-all duration-200 flex flex-col justify-between gap-4 group',
                        ]"
                        @click="selectSeriesFromCard(item.code)"
                    >
                        <div class="space-y-3">
                            <div class="flex items-start justify-between gap-2">
                                <div class="space-y-1">
                                    <span class="inline-block px-2 py-0.5 rounded-xs bg-slate-100 text-slate-600 text-[10px] font-extrabold uppercase tracking-wider">
                                        {{ item.code }} • {{ item.year }}
                                    </span>
                                    <h3 class="text-sm font-bold text-slate-800 leading-snug">
                                        {{ item.title }}
                                    </h3>
                                </div>

                                <span
                                    v-if="hasTrendForCode(item.code)"
                                    class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-emerald-50 text-[#006c3a] border border-emerald-200/80 text-[10px] font-bold shrink-0"
                                >
                                    <span>Grafik</span>
                                    <ArrowUpRight class="w-3 h-3" />
                                </span>
                            </div>

                            <div class="flex items-baseline gap-2.5">
                                <span
                                    :class="[
                                        item.status_tone === 'warning'
                                            ? 'text-amber-600'
                                            : item.status_tone === 'neutral'
                                              ? 'text-slate-800'
                                              : 'text-[#024425]',
                                        'text-2xl sm:text-3xl font-extrabold tracking-tight tabular-nums',
                                    ]"
                                >
                                    {{ item.value_display }}
                                </span>
                            </div>
                        </div>

                        <div class="pt-3 border-t border-slate-100 space-y-1.5 text-xs">
                            <div v-if="item.delta_label" class="flex items-center gap-1.5 font-semibold text-slate-600">
                                <TrendingDown
                                    v-if="item.delta_label.toLowerCase().includes('turun')"
                                    class="w-3.5 h-3.5 text-[#006c3a] shrink-0"
                                />
                                <TrendingUp v-else class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                <span>{{ item.delta_label }}</span>
                            </div>
                            <div v-if="item.target_label" class="flex items-center gap-1.5 text-[11px] font-bold text-slate-500">
                                <Target class="w-3.5 h-3.5 text-amber-600 shrink-0" />
                                <span>{{ item.target_label }}</span>
                            </div>
                        </div>
                    </article>
                </div>
            </section>

            <!-- 2. GRAFIK TREN INTERAKTIF MULTI-INDIKATOR -->
            <section id="grafik-tren-section" class="max-w-7xl mx-auto px-4 sm:px-8 scroll-mt-24">
                <div class="bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden">
                    <!-- Chart Top Controls -->
                    <div class="p-5 sm:p-6 border-b border-slate-100 flex flex-col lg:flex-row lg:items-center justify-between gap-4">
                        <div class="space-y-1">
                            <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                Visualisasi Tren Tahunan (Realisasi vs Target)
                            </span>
                            <h2 class="text-lg sm:text-xl font-extrabold text-[#024425]">
                                {{ activeSeries ? activeSeries.name : 'Tren Indikator Makro' }}
                                <span v-if="activeSeries?.unit" class="text-slate-400 font-semibold text-sm">
                                    ({{ activeSeries.unit }})
                                </span>
                            </h2>
                        </div>

                        <div class="flex flex-wrap items-center gap-2">
                            <!-- Indicator Series Switcher -->
                            <div class="flex flex-wrap items-center gap-1 bg-slate-100 p-1 rounded-sm">
                                <button
                                    v-for="s in availableSeries"
                                    :key="s.code"
                                    type="button"
                                    :class="[
                                        activeSeriesCode === s.code
                                            ? 'bg-[#024425] text-white shadow-2xs'
                                            : 'text-slate-600 hover:text-[#024425]',
                                        'px-3 py-1.5 rounded-xs text-xs font-bold transition-all cursor-pointer',
                                    ]"
                                    @click="
                                        activeSeriesCode = s.code;
                                        hoveredIndex = null;
                                    "
                                >
                                    {{ s.code }}
                                </button>
                            </div>

                            <!-- Line vs Bar Toggle -->
                            <div class="flex items-center gap-1 bg-slate-100 p-1 rounded-sm">
                                <button
                                    type="button"
                                    title="Grafik Kurva Halus"
                                    :class="[
                                        chartMode === 'line' ? 'bg-white text-[#024425] shadow-2xs' : 'text-slate-500',
                                        'px-2.5 py-1.5 rounded-xs text-xs font-bold inline-flex items-center gap-1 cursor-pointer',
                                    ]"
                                    @click="chartMode = 'line'"
                                >
                                    <LineChart class="w-3.5 h-3.5" />
                                    <span class="hidden sm:inline">Kurva</span>
                                </button>
                                <button
                                    type="button"
                                    title="Grafik Batang"
                                    :class="[
                                        chartMode === 'bar' ? 'bg-white text-[#024425] shadow-2xs' : 'text-slate-500',
                                        'px-2.5 py-1.5 rounded-xs text-xs font-bold inline-flex items-center gap-1 cursor-pointer',
                                    ]"
                                    @click="chartMode = 'bar'"
                                >
                                    <BarChart3 class="w-3.5 h-3.5" />
                                    <span class="hidden sm:inline">Batang</span>
                                </button>
                            </div>
                        </div>
                    </div>

                    <!-- Interactive Inspector Strip (Always Crisp on Mobile & Desktop) -->
                    <div
                        v-if="activePointDetail"
                        class="px-5 sm:px-6 py-3 bg-emerald-50/55 border-b border-emerald-100 flex flex-wrap items-center justify-between gap-3 text-xs"
                    >
                        <div class="flex flex-wrap items-center gap-4">
                            <span class="px-2.5 py-1 rounded-xs bg-[#024425] text-white font-extrabold tabular-nums">
                                Tahun {{ activePointDetail.point.year }}
                            </span>
                            <span class="inline-flex items-center gap-1.5 font-bold text-[#024425]">
                                <span class="w-2.5 h-2.5 rounded-full bg-[#006c3a]" />
                                Realisasi:
                                <strong class="text-sm tabular-nums">
                                    {{ formatNum(activePointDetail.point.realization) }} {{ activeSeries?.unit }}
                                </strong>
                            </span>
                            <span class="inline-flex items-center gap-1.5 font-bold text-amber-800">
                                <span class="w-2.5 h-2.5 rounded-full bg-amber-500" />
                                Target:
                                <strong class="text-sm tabular-nums">
                                    {{ formatNum(activePointDetail.point.target) }} {{ activeSeries?.unit }}
                                </strong>
                            </span>
                        </div>
                        <span class="text-[11px] text-slate-500">
                            Arahkan kursor atau ketuk titik tahun pada grafik untuk melihat detail.
                        </span>
                    </div>

                    <!-- Responsive SVG Chart Canvas -->
                    <div class="p-4 sm:p-6 overflow-x-auto">
                        <div class="min-w-[520px]">
                            <svg
                                :viewBox="`0 0 ${W} ${H}`"
                                class="w-full h-auto max-h-[340px] select-none"
                                role="img"
                                :aria-label="`Grafik tren ${activeSeries?.name || 'indikator makro'}`"
                            >
                                <defs>
                                    <linearGradient id="emeraldAreaGrad" x1="0" y1="0" x2="0" y2="1">
                                        <stop offset="0%" stop-color="#006c3a" stop-opacity="0.28" />
                                        <stop offset="100%" stop-color="#006c3a" stop-opacity="0.02" />
                                    </linearGradient>
                                </defs>

                                <!-- Horizontal Soft Grid Lines -->
                                <g v-for="(gl, idx) in chartGeometry.gridLines" :key="`gl-${idx}`">
                                    <line
                                        :x1="PAD.left"
                                        :y1="gl.y"
                                        :x2="W - PAD.right"
                                        :y2="gl.y"
                                        stroke="#e2e8f0"
                                        stroke-dasharray="3 3"
                                        stroke-width="1"
                                    />
                                    <text
                                        :x="PAD.left - 10"
                                        :y="gl.y + 4"
                                        text-anchor="end"
                                        class="fill-slate-400 text-[11px] font-semibold"
                                    >
                                        {{ gl.label }}
                                    </text>
                                </g>

                                <!-- LINE / AREA MODE -->
                                <template v-if="chartMode === 'line'">
                                    <path
                                        v-if="chartGeometry.realAreaPath"
                                        :d="chartGeometry.realAreaPath"
                                        fill="url(#emeraldAreaGrad)"
                                    />
                                    <path
                                        v-if="chartGeometry.targetLinePath"
                                        :d="chartGeometry.targetLinePath"
                                        fill="none"
                                        stroke="#d97706"
                                        stroke-width="2"
                                        stroke-dasharray="6 5"
                                    />
                                    <path
                                        v-if="chartGeometry.realLinePath"
                                        :d="chartGeometry.realLinePath"
                                        fill="none"
                                        stroke="#006c3a"
                                        stroke-width="3"
                                        stroke-linecap="round"
                                    />

                                    <!-- Data Points & Hit Targets -->
                                    <g
                                        v-for="(c, idx) in chartGeometry.coords"
                                        :key="`pt-${c.point.id}`"
                                        class="cursor-pointer"
                                        @mouseenter="hoveredIndex = idx"
                                        @click="hoveredIndex = idx"
                                    >
                                        <!-- Vertical Hover Guide -->
                                        <line
                                            v-if="activePointDetail?.point.id === c.point.id"
                                            :x1="c.x"
                                            :y1="PAD.top"
                                            :x2="c.x"
                                            :y2="H - PAD.bottom"
                                            stroke="#006c3a"
                                            stroke-opacity="0.22"
                                            stroke-width="1.5"
                                        />

                                        <!-- Target Dot -->
                                        <circle
                                            :cx="c.x"
                                            :cy="c.yTarget"
                                            :r="activePointDetail?.point.id === c.point.id ? 4.5 : 3"
                                            fill="#ffffff"
                                            stroke="#d97706"
                                            stroke-width="2"
                                        />

                                        <!-- Realization Dot -->
                                        <circle
                                            :cx="c.x"
                                            :cy="c.yReal"
                                            :r="activePointDetail?.point.id === c.point.id ? 6.5 : 4.5"
                                            fill="#024425"
                                            stroke="#ffffff"
                                            stroke-width="2.5"
                                        />

                                        <!-- Value Label above Realization Dot -->
                                        <text
                                            :x="c.x"
                                            :y="c.yReal - 12"
                                            text-anchor="middle"
                                            class="fill-[#024425] text-[11px] font-extrabold"
                                        >
                                            {{ formatNum(c.point.realization) }}
                                        </text>

                                        <!-- Year Label on X-axis -->
                                        <text
                                            :x="c.x"
                                            :y="H - 14"
                                            text-anchor="middle"
                                            :class="
                                                activePointDetail?.point.id === c.point.id
                                                    ? 'fill-[#024425] font-extrabold text-[12px]'
                                                    : 'fill-slate-500 font-semibold text-[11px]'
                                            "
                                        >
                                            {{ c.point.year }}
                                        </text>

                                        <!-- Invisible wide hit target for touch/hover -->
                                        <rect
                                            :x="c.x - 32"
                                            :y="PAD.top"
                                            width="64"
                                            :height="H - PAD.top - PAD.bottom + 24"
                                            fill="transparent"
                                        />
                                    </g>
                                </template>

                                <!-- BAR MODE -->
                                <template v-else>
                                    <g
                                        v-for="(c, idx) in chartGeometry.coords"
                                        :key="`bar-${c.point.id}`"
                                        class="cursor-pointer"
                                        @mouseenter="hoveredIndex = idx"
                                        @click="hoveredIndex = idx"
                                    >
                                        <!-- Realization Bar -->
                                        <rect
                                            :x="c.x - 20"
                                            :y="c.yReal"
                                            width="18"
                                            :height="Math.max(4, H - PAD.bottom - c.yReal)"
                                            rx="3"
                                            :fill="activePointDetail?.point.id === c.point.id ? '#024425' : '#006c3a'"
                                        />
                                        <!-- Target Bar -->
                                        <rect
                                            :x="c.x + 2"
                                            :y="c.yTarget"
                                            width="18"
                                            :height="Math.max(4, H - PAD.bottom - c.yTarget)"
                                            rx="3"
                                            fill="#f59e0b"
                                            fill-opacity="0.75"
                                        />
                                        <text
                                            :x="c.x - 11"
                                            :y="c.yReal - 7"
                                            text-anchor="middle"
                                            class="fill-[#024425] text-[10px] font-extrabold"
                                        >
                                            {{ formatNum(c.point.realization) }}
                                        </text>
                                        <text
                                            :x="c.x"
                                            :y="H - 14"
                                            text-anchor="middle"
                                            :class="
                                                activePointDetail?.point.id === c.point.id
                                                    ? 'fill-[#024425] font-extrabold text-[12px]'
                                                    : 'fill-slate-500 font-semibold text-[11px]'
                                            "
                                        >
                                            {{ c.point.year }}
                                        </text>
                                    </g>
                                </template>
                            </svg>
                        </div>

                        <!-- Legend -->
                        <div class="mt-3 pt-3 border-t border-slate-100 flex flex-wrap items-center justify-center gap-6 text-xs font-semibold text-slate-600">
                            <span class="inline-flex items-center gap-2">
                                <span class="w-4 h-1 rounded-full bg-[#006c3a]" />
                                <span>Realisasi Kabupaten Pringsewu</span>
                            </span>
                            <span class="inline-flex items-center gap-2">
                                <span class="w-4 h-0.5 border-t-2 border-dashed border-amber-600" />
                                <span>Target Perencanaan (RPJMD / RKPD)</span>
                            </span>
                        </div>
                    </div>
                </div>
            </section>

            <!-- 3. EMPAT KLASTER CAPAIAN SEKTORAL -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 space-y-5">
                <div>
                    <h2 class="text-lg sm:text-xl font-extrabold text-[#024425] tracking-tight">
                        Capaian Pembangunan per Sektor Strategis
                    </h2>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Realisasi indikator kunci pada empat pilar pembangunan: Infrastruktur, Sosial &amp; SDM, Ekonomi Daerah, serta Lingkungan Hidup.
                    </p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-5">
                    <div
                        v-for="cluster in sectoralClusters"
                        :key="cluster.key"
                        class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col"
                    >
                        <div class="px-5 py-4 border-b border-slate-100 bg-slate-50/70 flex items-center gap-3">
                            <div class="w-9 h-9 rounded-sm bg-[#024425] text-white flex items-center justify-center shrink-0">
                                <component :is="cluster.icon" class="w-4 h-4 text-emerald-300" />
                            </div>
                            <div class="min-w-0">
                                <h3 class="text-sm font-extrabold text-[#024425]">
                                    {{ cluster.title }}
                                </h3>
                                <p class="text-[11px] text-slate-500 truncate">
                                    {{ cluster.subtitle }}
                                </p>
                            </div>
                        </div>

                        <div class="p-5 space-y-5 flex-1">
                            <div
                                v-for="ind in cluster.items"
                                :key="ind.id"
                                class="space-y-2"
                            >
                                <div class="flex flex-wrap items-baseline justify-between gap-2">
                                    <span class="text-xs sm:text-[13px] font-bold text-slate-800">
                                        {{ ind.title }}
                                    </span>
                                    <div class="flex items-center gap-2 shrink-0">
                                        <span class="text-xs sm:text-sm font-extrabold text-[#024425] tabular-nums">
                                            {{ ind.value_display }}
                                        </span>
                                        <span
                                            v-if="ind.target_label"
                                            class="text-[10px] font-semibold px-2 py-0.5 rounded-xs bg-slate-100 text-slate-600"
                                        >
                                            {{ ind.target_label }}
                                        </span>
                                    </div>
                                </div>

                                <!-- Smooth Progress Bar -->
                                <div class="w-full h-2 rounded-full bg-slate-100 overflow-hidden">
                                    <div
                                        :style="{ width: `${Math.min(100, Math.max(4, ind.progress_percent))}%` }"
                                        :class="[
                                            ind.status_tone === 'warning'
                                                ? 'bg-amber-500'
                                                : 'bg-gradient-to-r from-[#024425] to-[#006c3a]',
                                            'h-full rounded-full transition-all duration-700',
                                        ]"
                                    />
                                </div>

                                <div class="flex items-center justify-between gap-2 text-[11px] text-slate-500">
                                    <span class="line-clamp-1">{{ ind.delta_label || ind.notes }}</span>
                                    <span class="font-bold text-[#006c3a] tabular-nums shrink-0">
                                        {{ ind.progress_percent }}%
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            <!-- 4. TABEL RINGKASAN DATA LENGKAP -->
            <section id="tabel-data-lengkap" class="max-w-7xl mx-auto px-4 sm:px-8 scroll-mt-24">
                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-4 border-b border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <div>
                            <h2 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                Tabel Ringkasan Seluruh Indikator Capaian
                            </h2>
                            <p class="text-[11px] text-slate-500">
                                Rekapitulasi data makro dan sektoral yang dikelola secara periodik oleh BAPPERIDA.
                            </p>
                        </div>

                        <div class="flex flex-wrap items-center gap-1.5 text-[11px]">
                            <button
                                v-for="sec in [
                                    { id: 'all', label: 'Semua' },
                                    { id: 'makro', label: 'Makro' },
                                    { id: 'infrastruktur', label: 'Infrastruktur' },
                                    { id: 'sosial', label: 'Sosial & SDM' },
                                    { id: 'ekonomi', label: 'Ekonomi' },
                                    { id: 'lingkungan', label: 'Lingkungan' },
                                ]"
                                :key="sec.id"
                                type="button"
                                :class="[
                                    activeSectorFilter === sec.id
                                        ? 'bg-[#024425] text-white'
                                        : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                    'px-2.5 py-1.5 rounded-xs font-bold transition-colors cursor-pointer',
                                ]"
                                @click="activeSectorFilter = sec.id"
                            >
                                {{ sec.label }}
                            </button>
                        </div>
                    </div>

                    <div class="overflow-x-auto">
                        <table class="w-full text-left border-collapse text-xs">
                            <thead>
                                <tr class="bg-slate-50 border-b border-slate-200 text-[11px] font-extrabold uppercase tracking-wider text-slate-500">
                                    <th class="px-5 py-3">Indikator</th>
                                    <th class="px-4 py-3">Klaster</th>
                                    <th class="px-4 py-3 text-right">Realisasi</th>
                                    <th class="px-4 py-3">Target</th>
                                    <th class="px-4 py-3">Keterangan / Tren</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100">
                                <tr
                                    v-for="row in filteredTableIndicators"
                                    :key="`tbl-${row.id}`"
                                    class="hover:bg-emerald-50/35 transition-colors"
                                >
                                    <td class="px-5 py-3.5 font-bold text-slate-900">
                                        {{ row.title }}
                                        <span class="block text-[10px] font-normal text-slate-400">
                                            Tahun {{ row.year }}
                                        </span>
                                    </td>
                                    <td class="px-4 py-3.5">
                                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 font-semibold text-[10px]">
                                            {{ sectionBadgeLabel(row.section) }}
                                        </span>
                                    </td>
                                    <td class="px-4 py-3.5 text-right font-extrabold text-[#024425] tabular-nums whitespace-nowrap">
                                        {{ row.value_display }}
                                    </td>
                                    <td class="px-4 py-3.5 text-slate-600 whitespace-nowrap">
                                        {{ row.target_label || '-' }}
                                    </td>
                                    <td class="px-4 py-3.5 text-slate-500 max-w-xs">
                                        {{ row.delta_label || row.notes || '-' }}
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>

                    <div class="px-5 py-3 bg-slate-50/80 border-t border-slate-100 flex items-center gap-2 text-[11px] text-slate-500">
                        <Info class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                        <span>
                            Data diperbarui secara berkala berdasarkan rilis resmi Badan Pusat Statistik (BPS) dan dokumen evaluasi kinerja BAPPERIDA Kabupaten Pringsewu.
                        </span>
                    </div>
                </div>
            </section>
        </div>
    </PublicLayout>
</template>

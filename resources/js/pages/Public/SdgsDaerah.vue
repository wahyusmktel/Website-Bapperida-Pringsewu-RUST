<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    Globe,
    Target,
    BarChart3,
    Star,
    Handshake,
    FileText,
    Search,
    Building2,
    CheckCircle2,
    ArrowRight,
    X,
    Compass,
    Map as MapIcon,
    Sprout,
    TrendingUp,
    ExternalLink,
} from 'lucide-vue-next';

interface SdgsGoalItem {
    id: string;
    goal_number: number;
    pillar: 'sosial' | 'ekonomi' | 'lingkungan' | 'hukum' | string;
    title: string;
    color_hex: string;
    target_percent: number;
    achieved_percent: number;
    indicators_count: number;
    indicators_achieved: number;
    data_year: number;
    summary: string;
    priority_programs: string | null;
    lead_opd: string;
    is_priority: boolean;
}

interface SdgsPartnershipItem {
    id: string;
    platform_type: 'pemerintah' | 'akademisi' | 'usaha_csr' | 'masyarakat' | string;
    partner_name: string;
    role_label: string;
    program_focus: string | null;
    description: string;
    accent_color: string;
    website_url: string | null;
    sort_order: number;
}

interface Props {
    goals: SdgsGoalItem[];
    partnerships: SdgsPartnershipItem[];
    showSdgsCollaboration: boolean;
}

const props = defineProps<Props>();

type SectionTab = 'ringkasan' | 'indikator' | 'prioritas' | 'kemitraan' | 'laporan';
type PillarFilter = 'all' | 'sosial' | 'ekonomi' | 'lingkungan' | 'hukum';

const activeSection = ref<SectionTab>('ringkasan');
const activePillar = ref<PillarFilter>('all');
const searchQuery = ref('');
const selectedGoal = ref<SdgsGoalItem | null>(null);

const sectionMenus: { key: SectionTab; label: string; icon: typeof Globe }[] = [
    { key: 'ringkasan', label: 'Ringkasan SDGs', icon: Globe },
    { key: 'indikator', label: 'Capaian Indikator', icon: BarChart3 },
    { key: 'prioritas', label: 'Fokus Prioritas', icon: Star },
    { key: 'kemitraan', label: 'Kemitraan SDGs', icon: Handshake },
    { key: 'laporan', label: 'Laporan & RAD TPB', icon: FileText },
];

const pillarMeta: Record<string, { label: string; short: string; color: string; bg: string; desc: string }> = {
    sosial: {
        label: 'Pilar Pembangunan Sosial',
        short: 'Sosial',
        color: '#E5243B',
        bg: 'bg-rose-50 text-rose-800 border-rose-200',
        desc: 'Tujuan 1, 2, 3, 4, dan 5 — Pengentasan kemiskinan, ketahanan pangan, kesehatan, pendidikan, dan kesetaraan.',
    },
    ekonomi: {
        label: 'Pilar Pembangunan Ekonomi',
        short: 'Ekonomi',
        color: '#A21942',
        bg: 'bg-amber-50 text-amber-900 border-amber-200',
        desc: 'Tujuan 7, 8, 9, dan 10 — Energi bersih, pertumbuhan ekonomi inklusif, infrastruktur, dan pemerataan wilayah.',
    },
    lingkungan: {
        label: 'Pilar Pembangunan Lingkungan',
        short: 'Lingkungan',
        color: '#006c3a',
        bg: 'bg-emerald-50 text-[#024425] border-emerald-200',
        desc: 'Tujuan 6, 11, 12, 13, 14, dan 15 — Air bersih, kota berkelanjutan, iklim, ekosistem perairan & daratan.',
    },
    hukum: {
        label: 'Pilar Hukum & Tata Kelola',
        short: 'Hukum & Tata Kelola',
        color: '#00689D',
        bg: 'bg-sky-50 text-sky-900 border-sky-200',
        desc: 'Tujuan 16 dan 17 — Kelembagaan pemerintahan yang bersih, akuntabel, serta kemitraan multi-pihak.',
    },
};

const overallStats = computed(() => {
    const list = props.goals;
    if (list.length === 0) {
        return {
            avgAchieved: 0,
            avgTarget: 0,
            totalIndicators: 0,
            achievedIndicators: 0,
            indicatorRate: 0,
            priorityCount: 0,
            latestYear: 2025,
        };
    }
    const avgAchieved = list.reduce((a, g) => a + g.achieved_percent, 0) / list.length;
    const avgTarget = list.reduce((a, g) => a + g.target_percent, 0) / list.length;
    const totalIndicators = list.reduce((a, g) => a + g.indicators_count, 0);
    const achievedIndicators = list.reduce((a, g) => a + g.indicators_achieved, 0);
    const indicatorRate = totalIndicators > 0 ? (achievedIndicators / totalIndicators) * 100 : 0;
    const priorityCount = list.filter((g) => g.is_priority).length;
    const latestYear = Math.max(...list.map((g) => g.data_year));
    return {
        avgAchieved: Number(avgAchieved.toFixed(1)),
        avgTarget: Number(avgTarget.toFixed(1)),
        totalIndicators,
        achievedIndicators,
        indicatorRate: Number(indicatorRate.toFixed(1)),
        priorityCount,
        latestYear,
    };
});

// SVG Circular Ring metrics
const ringRadius = 64;
const ringCircumference = 2 * Math.PI * ringRadius;
const ringDashOffset = computed(
    () => ringCircumference * (1 - Math.min(100, Math.max(0, overallStats.value.avgAchieved)) / 100)
);

const pillarSummaries = computed(() =>
    (['sosial', 'ekonomi', 'lingkungan', 'hukum'] as const).map((key) => {
        const items = props.goals.filter((g) => g.pillar === key);
        const avg = items.length > 0 ? items.reduce((a, g) => a + g.achieved_percent, 0) / items.length : 0;
        const indTotal = items.reduce((a, g) => a + g.indicators_count, 0);
        const indDone = items.reduce((a, g) => a + g.indicators_achieved, 0);
        return {
            key,
            ...pillarMeta[key],
            count: items.length,
            avg: Number(avg.toFixed(1)),
            indTotal,
            indDone,
        };
    })
);

const filteredGoals = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.goals.filter((g) => {
        const matchPillar = activePillar.value === 'all' || g.pillar === activePillar.value;
        const matchQ =
            !q ||
            g.title.toLowerCase().includes(q) ||
            g.summary.toLowerCase().includes(q) ||
            g.lead_opd.toLowerCase().includes(q) ||
            String(g.goal_number) === q;
        return matchPillar && matchQ;
    });
});

const priorityGoals = computed(() => props.goals.filter((g) => g.is_priority));

const parseProgramList = (raw?: string | null): string[] => {
    if (!raw) return [];
    return raw
        .split(/[;\n]+/)
        .map((s) => s.trim())
        .filter(Boolean);
};

const activePlatformFilter = ref<'all' | 'pemerintah' | 'akademisi' | 'usaha_csr' | 'masyarakat'>('all');

const platformLabels: Record<string, string> = {
    pemerintah: 'Pemerintah & OPD',
    akademisi: 'Akademisi & Kampus',
    usaha_csr: 'Pelaku Usaha & CSR',
    masyarakat: 'Masyarakat, Pekon & Media',
};

const filteredPartnerships = computed(() => {
    const list = props.partnerships ?? [];
    if (activePlatformFilter.value === 'all') return list;
    return list.filter((p) => p.platform_type === activePlatformFilter.value);
});
</script>

<template>
    <Head>
        <title>SDGs Daerah (TPB) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Dashboard pencapaian 17 Tujuan Pembangunan Berkelanjutan (TPB/SDGs) Kabupaten Pringsewu sesuai Perbup No. 23 Tahun 2022 tentang RAD SDGs Daerah."
        />
        <meta property="og:title" content="SDGs Daerah - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pantau capaian 17 Tujuan SDGs, 4 Pilar Pembangunan, indikator RAD TPB, fokus prioritas, dan kemitraan pembangunan Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="SDGs Daerah">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">SDGs Daerah</span>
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
                            <Globe class="w-3.5 h-3.5" />
                            <span>Tujuan Pembangunan Berkelanjutan (TPB)</span>
                        </span>
                        <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-bold text-[#024425]">
                            Perbup Pringsewu No. 23 Tahun 2022
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        SDGs Daerah Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Pemantauan pencapaian 17 Tujuan Pembangunan Berkelanjutan (Sustainable Development Goals) dalam kerangka Rencana Aksi Daerah (RAD) TPB Kabupaten Pringsewu lintas 4 pilar pembangunan.
                    </p>
                </div>

                <!-- Quick KPI Counters -->
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 shrink-0">
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Capaian {{ overallStats.latestYear }}</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">{{ overallStats.avgAchieved }}%</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Tujuan TPB</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">{{ goals.length }} Tujuan</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Indikator RAD</span>
                        <span class="block text-lg font-extrabold text-[#006c3a] tabular-nums">
                            {{ overallStats.achievedIndicators }}/{{ overallStats.totalIndicators }}
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Fokus Prioritas</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">{{ overallStats.priorityCount }} Tujuan</span>
                    </div>
                </div>
            </div>
        </section>

        <!-- Main Layout: Sidebar Navigation + Content -->
        <section class="max-w-7xl mx-auto px-4 sm:px-8 py-8 sm:py-10">
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Left Menu Sidebar -->
                <aside class="lg:col-span-3 space-y-4 lg:sticky lg:top-24">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4">
                        <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] mb-3 pb-2 border-b border-slate-100">
                            Menu SDGs Daerah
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

                    <!-- Quick Cross-Links -->
                    <div class="hidden lg:block bg-[#024425] text-white rounded-md p-4 space-y-3">
                        <div class="text-[11px] font-bold uppercase tracking-wider text-emerald-300">
                            Integrasi Data Daerah
                        </div>
                        <p class="text-xs text-emerald-50/90 leading-relaxed">
                            Capaian SDGs terhubung langsung dengan indikator makro pembangunan dan pemetaan spasial 9 kecamatan.
                        </p>
                        <div class="space-y-1.5 pt-1">
                            <Link
                                href="/capaian-pembangunan"
                                class="flex items-center justify-between px-3 py-2 rounded-sm bg-white/10 hover:bg-white/20 text-xs font-semibold transition-colors"
                            >
                                <span class="inline-flex items-center gap-2">
                                    <TrendingUp class="w-3.5 h-3.5 text-emerald-300" />
                                    Capaian Pembangunan
                                </span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                            <Link
                                href="/gis"
                                class="flex items-center justify-between px-3 py-2 rounded-sm bg-white/10 hover:bg-white/20 text-xs font-semibold transition-colors"
                            >
                                <span class="inline-flex items-center gap-2">
                                    <MapIcon class="w-3.5 h-3.5 text-emerald-300" />
                                    Peta WebGIS Pringsewu
                                </span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                            <Link
                                href="/potensi-daerah"
                                class="flex items-center justify-between px-3 py-2 rounded-sm bg-white/10 hover:bg-white/20 text-xs font-semibold transition-colors"
                            >
                                <span class="inline-flex items-center gap-2">
                                    <Sprout class="w-3.5 h-3.5 text-emerald-300" />
                                    Potensi Daerah
                                </span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                        </div>
                    </div>
                </aside>

                <!-- Main Content Area -->
                <div class="lg:col-span-9 space-y-6">
                    <!-- TAB 1: RINGKASAN SDGs -->
                    <template v-if="activeSection === 'ringkasan'">
                        <!-- Top Summary Row: Circular Gauge + 4 Pillar Bars -->
                        <div class="grid grid-cols-1 md:grid-cols-12 gap-5">
                            <!-- Circular Ring Gauge -->
                            <div class="md:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 flex flex-col items-center justify-center text-center">
                                <span class="text-[11px] font-extrabold uppercase tracking-wider text-slate-400">
                                    Rata-rata Capaian SDGs {{ overallStats.latestYear }}
                                </span>
                                <div class="relative w-40 h-40 my-3 flex items-center justify-center">
                                    <svg class="w-40 h-40 -rotate-90" viewBox="0 0 160 160" aria-hidden="true">
                                        <circle
                                            cx="80"
                                            cy="80"
                                            :r="ringRadius"
                                            fill="none"
                                            stroke="#e2e8f0"
                                            stroke-width="14"
                                        />
                                        <circle
                                            cx="80"
                                            cy="80"
                                            :r="ringRadius"
                                            fill="none"
                                            stroke="#006c3a"
                                            stroke-width="14"
                                            stroke-linecap="round"
                                            :stroke-dasharray="ringCircumference"
                                            :stroke-dashoffset="ringDashOffset"
                                            class="transition-all duration-700"
                                        />
                                    </svg>
                                    <div class="absolute inset-0 flex flex-col items-center justify-center">
                                        <span class="text-3xl font-extrabold text-[#024425] tabular-nums">
                                            {{ overallStats.avgAchieved }}%
                                        </span>
                                        <span class="text-[10px] font-semibold text-slate-500">
                                            Target {{ overallStats.avgTarget }}%
                                        </span>
                                    </div>
                                </div>
                                <div class="w-full grid grid-cols-2 gap-2 pt-2 border-t border-slate-100 text-left">
                                    <div class="bg-slate-50 rounded-sm px-3 py-2">
                                        <span class="block text-[10px] font-bold text-slate-400 uppercase">Indikator Tercapai</span>
                                        <span class="text-xs font-extrabold text-[#024425] tabular-nums">
                                            {{ overallStats.achievedIndicators }} / {{ overallStats.totalIndicators }} ({{ overallStats.indicatorRate }}%)
                                        </span>
                                    </div>
                                    <div class="bg-slate-50 rounded-sm px-3 py-2">
                                        <span class="block text-[10px] font-bold text-slate-400 uppercase">Cakupan Tujuan</span>
                                        <span class="text-xs font-extrabold text-[#006c3a] tabular-nums">
                                            {{ goals.length }} Tujuan Aktif
                                        </span>
                                    </div>
                                </div>
                            </div>

                            <!-- 4 Pilar Pembangunan SDGs -->
                            <div class="md:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                                    <div>
                                        <h3 class="text-sm font-extrabold text-[#024425]">Statistik 4 Pilar Pembangunan SDGs</h3>
                                        <p class="text-[11px] text-slate-500">Klik salah satu pilar untuk memfilter 17 tujuan di bawah.</p>
                                    </div>
                                </div>

                                <div class="space-y-3.5">
                                    <button
                                        v-for="p in pillarSummaries"
                                        :key="p.key"
                                        type="button"
                                        class="w-full text-left group cursor-pointer"
                                        @click="activePillar = activePillar === p.key ? 'all' : p.key"
                                    >
                                        <div class="flex items-center justify-between text-xs mb-1">
                                            <span class="font-bold text-slate-800 group-hover:text-[#024425] flex items-center gap-2">
                                                <span
                                                    class="w-2.5 h-2.5 rounded-full shrink-0"
                                                    :style="{ backgroundColor: p.color }"
                                                />
                                                <span>{{ p.label }}</span>
                                                <span class="text-[10px] font-semibold text-slate-400">({{ p.count }} Tujuan)</span>
                                            </span>
                                            <span class="font-extrabold text-[#024425] tabular-nums">{{ p.avg }}%</span>
                                        </div>
                                        <div class="h-2.5 w-full rounded-xs bg-slate-100 overflow-hidden">
                                            <div
                                                class="h-full rounded-xs transition-all duration-500"
                                                :style="{ width: `${p.avg}%`, backgroundColor: p.color }"
                                            />
                                        </div>
                                        <p class="text-[10px] text-slate-500 mt-1">
                                            {{ p.indDone }} dari {{ p.indTotal }} indikator RAD tercapai
                                        </p>
                                    </button>
                                </div>
                            </div>
                        </div>

                        <!-- Filter & Search Bar -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <button
                                    type="button"
                                    :class="[
                                        activePillar === 'all'
                                            ? 'bg-[#024425] text-white'
                                            : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                        'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer transition-colors',
                                    ]"
                                    @click="activePillar = 'all'"
                                >
                                    Semua ({{ goals.length }})
                                </button>
                                <button
                                    v-for="p in pillarSummaries"
                                    :key="`f-${p.key}`"
                                    type="button"
                                    :class="[
                                        activePillar === p.key
                                            ? 'bg-[#024425] text-white'
                                            : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                        'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer transition-colors',
                                    ]"
                                    @click="activePillar = p.key"
                                >
                                    {{ p.short }} ({{ p.count }})
                                </button>
                            </div>
                            <div class="relative w-full sm:w-64">
                                <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                <input
                                    v-model="searchQuery"
                                    type="text"
                                    placeholder="Cari tujuan, nomor, atau OPD..."
                                    class="w-full pl-8 pr-3 py-1.5 rounded-sm border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                                />
                            </div>
                        </div>

                        <!-- 17 Official Colorful SDGs Cards Grid -->
                        <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-4">
                            <article
                                v-for="g in filteredGoals"
                                :key="g.id"
                                class="group rounded-md overflow-hidden border border-slate-200/80 bg-white shadow-2xs hover:shadow-md transition-all cursor-pointer flex flex-col"
                                @click="selectedGoal = g"
                            >
                                <!-- Official SDGs Color Header Strip -->
                                <div
                                    class="px-4 py-3.5 text-white flex items-start justify-between gap-3"
                                    :style="{ backgroundColor: g.color_hex }"
                                >
                                    <div class="space-y-0.5 min-w-0">
                                        <span class="inline-block text-[10px] font-extrabold uppercase tracking-wider opacity-90">
                                            Tujuan {{ g.goal_number }} • {{ pillarMeta[g.pillar]?.short || g.pillar }}
                                        </span>
                                        <h4 class="text-sm font-extrabold leading-snug line-clamp-2">
                                            {{ g.title }}
                                        </h4>
                                    </div>
                                    <span class="w-9 h-9 rounded-sm bg-black/20 flex items-center justify-center text-base font-black shrink-0 tabular-nums">
                                        {{ g.goal_number }}
                                    </span>
                                </div>

                                <!-- Card Body -->
                                <div class="p-4 flex-1 flex flex-col justify-between space-y-3">
                                    <p class="text-xs text-slate-600 leading-relaxed line-clamp-3">
                                        {{ g.summary }}
                                    </p>

                                    <div class="space-y-2 pt-2 border-t border-slate-100">
                                        <div class="flex items-center justify-between text-[11px]">
                                            <span class="font-semibold text-slate-500">
                                                Realisasi: <strong class="text-slate-900 tabular-nums">{{ g.achieved_percent }}%</strong>
                                            </span>
                                            <span class="font-semibold text-slate-500 tabular-nums">
                                                Target: {{ g.target_percent }}%
                                            </span>
                                        </div>
                                        <div class="h-2 w-full rounded-xs bg-slate-100 overflow-hidden">
                                            <div
                                                class="h-full rounded-xs transition-all"
                                                :style="{ width: `${g.achieved_percent}%`, backgroundColor: g.color_hex }"
                                            />
                                        </div>
                                        <div class="flex items-center justify-between text-[10px] text-slate-500 pt-0.5">
                                            <span>{{ g.indicators_achieved }}/{{ g.indicators_count }} Indikator</span>
                                            <span class="font-bold text-[#024425] group-hover:underline">Detail Program →</span>
                                        </div>
                                    </div>
                                </div>
                            </article>
                        </div>
                    </template>

                    <!-- TAB 2: CAPAIAN INDIKATOR -->
                    <template v-else-if="activeSection === 'indikator'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                            <div class="px-5 py-4 border-b border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div>
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Matriks Capaian Indikator RAD TPB/SDGs Kabupaten Pringsewu
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Perbandingan realisasi terhadap target tahun {{ overallStats.latestYear }} pada seluruh 17 Tujuan Pembangunan Berkelanjutan.
                                    </p>
                                </div>
                                <div class="relative w-full sm:w-60">
                                    <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                    <input
                                        v-model="searchQuery"
                                        type="text"
                                        placeholder="Cari tujuan / OPD..."
                                        class="w-full pl-8 pr-3 py-1.5 rounded-sm border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                                    />
                                </div>
                            </div>

                            <div class="overflow-x-auto">
                                <table class="w-full text-left border-collapse">
                                    <thead>
                                        <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                            <th class="px-4 py-3">Tujuan SDGs</th>
                                            <th class="px-4 py-3">Pilar</th>
                                            <th class="px-4 py-3 text-center">Indikator</th>
                                            <th class="px-4 py-3">Realisasi vs Target</th>
                                            <th class="px-4 py-3">OPD Pengampu</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-slate-100 text-xs">
                                        <tr
                                            v-for="g in filteredGoals"
                                            :key="`row-${g.id}`"
                                            class="hover:bg-emerald-50/40 cursor-pointer transition-colors"
                                            @click="selectedGoal = g"
                                        >
                                            <td class="px-4 py-3">
                                                <div class="flex items-center gap-2.5">
                                                    <span
                                                        class="w-7 h-7 rounded-xs text-white text-xs font-extrabold flex items-center justify-center shrink-0 tabular-nums"
                                                        :style="{ backgroundColor: g.color_hex }"
                                                    >
                                                        {{ g.goal_number }}
                                                    </span>
                                                    <span class="font-bold text-slate-900">{{ g.title }}</span>
                                                </div>
                                            </td>
                                            <td class="px-4 py-3 whitespace-nowrap">
                                                <span class="px-2 py-0.5 rounded-xs text-[10px] font-bold border" :class="pillarMeta[g.pillar]?.bg">
                                                    {{ pillarMeta[g.pillar]?.short || g.pillar }}
                                                </span>
                                            </td>
                                            <td class="px-4 py-3 text-center font-bold text-slate-700 tabular-nums whitespace-nowrap">
                                                {{ g.indicators_achieved }} / {{ g.indicators_count }}
                                            </td>
                                            <td class="px-4 py-3 min-w-[180px]">
                                                <div class="flex items-center justify-between text-[11px] mb-1 tabular-nums">
                                                    <span class="font-extrabold text-[#024425]">{{ g.achieved_percent }}%</span>
                                                    <span class="text-slate-400">Target {{ g.target_percent }}%</span>
                                                </div>
                                                <div class="h-2 rounded-xs bg-slate-100 overflow-hidden">
                                                    <div
                                                        class="h-full rounded-xs"
                                                        :style="{ width: `${g.achieved_percent}%`, backgroundColor: g.color_hex }"
                                                    />
                                                </div>
                                            </td>
                                            <td class="px-4 py-3 text-[11px] text-slate-600">
                                                {{ g.lead_opd }}
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 3: FOKUS PRIORITAS -->
                    <template v-else-if="activeSection === 'prioritas'">
                        <div class="space-y-4">
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5">
                                <h3 class="text-sm font-extrabold text-[#024425]">
                                    Fokus Prioritas Percepatan SDGs Kabupaten Pringsewu ({{ priorityGoals.length }} Tujuan Utama)
                                </h3>
                                <p class="text-xs text-slate-600 mt-1">
                                    Tujuan SDGs yang menjadi lokomotif prioritas dalam RPJMD dan RKPD Kabupaten Pringsewu dengan intervensi lintas Perangkat Daerah.
                                </p>
                            </div>

                            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                                <article
                                    v-for="g in priorityGoals"
                                    :key="`prio-${g.id}`"
                                    class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col"
                                >
                                    <div
                                        class="px-4 py-3 text-white flex items-center justify-between gap-2"
                                        :style="{ backgroundColor: g.color_hex }"
                                    >
                                        <div class="flex items-center gap-2.5 min-w-0">
                                            <span class="w-7 h-7 rounded-xs bg-black/20 flex items-center justify-center text-xs font-black shrink-0">
                                                {{ g.goal_number }}
                                            </span>
                                            <h4 class="text-sm font-extrabold truncate">{{ g.title }}</h4>
                                        </div>
                                        <span class="text-xs font-black tabular-nums shrink-0">{{ g.achieved_percent }}%</span>
                                    </div>
                                    <div class="p-4 space-y-3 flex-1 flex flex-col justify-between">
                                        <p class="text-xs text-slate-600 leading-relaxed">{{ g.summary }}</p>
                                        <div v-if="parseProgramList(g.priority_programs).length > 0" class="space-y-1.5">
                                            <span class="block text-[10px] font-extrabold uppercase tracking-wider text-[#024425]">
                                                Program Aksi Daerah:
                                            </span>
                                            <ul class="space-y-1">
                                                <li
                                                    v-for="(prog, idx) in parseProgramList(g.priority_programs)"
                                                    :key="idx"
                                                    class="flex items-start gap-1.5 text-xs text-slate-700"
                                                >
                                                    <CheckCircle2 class="w-3.5 h-3.5 text-[#006c3a] shrink-0 mt-0.5" />
                                                    <span>{{ prog }}</span>
                                                </li>
                                            </ul>
                                        </div>
                                        <div class="pt-2 border-t border-slate-100 flex items-center justify-between gap-2 text-[11px]">
                                            <span class="inline-flex items-center gap-1 text-slate-500 font-semibold truncate">
                                                <Building2 class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                                <span class="truncate">{{ g.lead_opd }}</span>
                                            </span>
                                            <button
                                                type="button"
                                                class="text-[#024425] font-bold hover:underline shrink-0 cursor-pointer"
                                                @click="selectedGoal = g"
                                            >
                                                Lihat Detail
                                            </button>
                                        </div>
                                    </div>
                                </article>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 4: KEMITRAAN SDGs -->
                    <template v-else-if="activeSection === 'kemitraan'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-3">
                                <div>
                                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                        4 Platform Partisipasi Pembangunan
                                    </span>
                                    <h3 class="text-base sm:text-lg font-extrabold text-[#024425] mt-0.5">
                                        Kemitraan Multi-Pihak SDGs Kabupaten Pringsewu
                                    </h3>
                                    <p class="text-xs sm:text-sm text-slate-600 mt-1 leading-relaxed">
                                        Pelaksanaan TPB/SDGs di Kabupaten Pringsewu mengedepankan prinsip inklusif <em>No One Left Behind</em> melalui sinergi empat platform utama pemangku kepentingan dan mitra kolaborasi daerah.
                                    </p>
                                </div>
                            </div>

                            <!-- Filter 4 Platform -->
                            <div class="flex flex-wrap items-center gap-1.5 pt-1">
                                <button
                                    type="button"
                                    :class="[
                                        activePlatformFilter === 'all'
                                            ? 'bg-[#024425] text-white'
                                            : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                        'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer transition-colors',
                                    ]"
                                    @click="activePlatformFilter = 'all'"
                                >
                                    Semua ({{ partnerships.length }})
                                </button>
                                <button
                                    v-for="(lbl, key) in platformLabels"
                                    :key="key"
                                    type="button"
                                    :class="[
                                        activePlatformFilter === key
                                            ? 'bg-[#024425] text-white'
                                            : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                        'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer transition-colors',
                                    ]"
                                    @click="activePlatformFilter = key as typeof activePlatformFilter"
                                >
                                    {{ lbl }}
                                </button>
                            </div>

                            <div v-if="filteredPartnerships.length > 0" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                                <article
                                    v-for="plat in filteredPartnerships"
                                    :key="plat.id"
                                    class="rounded-md border border-slate-200/90 p-4 space-y-2.5 bg-slate-50/50 flex flex-col justify-between"
                                    :style="{ borderTopWidth: '3px', borderTopColor: plat.accent_color || '#024425' }"
                                >
                                    <div class="space-y-2">
                                        <div class="flex flex-wrap items-center gap-1.5">
                                            <span
                                                class="text-[10px] font-extrabold uppercase tracking-wider"
                                                :style="{ color: plat.accent_color || '#024425' }"
                                            >
                                                {{ platformLabels[plat.platform_type] || plat.platform_type }}
                                            </span>
                                            <span v-if="plat.role_label" class="text-[10px] font-semibold text-slate-400">
                                                • {{ plat.role_label }}
                                            </span>
                                        </div>
                                        <h4 class="text-sm font-extrabold text-slate-900">{{ plat.partner_name }}</h4>
                                        <p class="text-xs text-slate-600 leading-relaxed">{{ plat.description }}</p>
                                    </div>

                                    <div v-if="plat.program_focus || plat.website_url" class="pt-2.5 border-t border-slate-200/70 space-y-1.5">
                                        <p v-if="plat.program_focus" class="text-[11px] text-slate-700">
                                            <strong class="text-[#024425]">Fokus Program:</strong> {{ plat.program_focus }}
                                        </p>
                                        <a
                                            v-if="plat.website_url"
                                            :href="plat.website_url"
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class="inline-flex items-center gap-1 text-[11px] font-bold text-[#006c3a] hover:underline"
                                        >
                                            <span>Kunjungi Tautan Mitra</span>
                                            <ExternalLink class="w-3 h-3" />
                                        </a>
                                    </div>
                                </article>
                            </div>
                            <div v-else class="rounded-md border border-dashed border-slate-200 p-6 text-center text-xs text-slate-500">
                                Belum ada mitra aktif pada kategori platform ini.
                            </div>

                            <!-- Program Kolaborasi CTA (hanya tampil jika diaktifkan di Admin) -->
                            <div
                                v-if="showSdgsCollaboration"
                                class="rounded-md bg-emerald-50/80 border border-emerald-200 p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                            >
                                <div>
                                    <h4 class="text-xs font-extrabold text-[#024425]">
                                        Ingin Berkolaborasi dalam Program RAD SDGs / Forum TJSLP Pringsewu?
                                    </h4>
                                    <p class="text-xs text-slate-600 mt-0.5">
                                        Sampaikan usulan kemitraan, riset bersama, atau permohonan data indikator SDGs melalui layanan resmi BAPPERIDA.
                                    </p>
                                </div>
                                <Link
                                    href="/layanan"
                                    class="inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shrink-0 self-start sm:self-auto"
                                >
                                    <span>Hubungi Tim SDGs</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </Link>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 5: LAPORAN & RAD TPB -->
                    <template v-else>
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                            <div>
                                <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                    Landasan Hukum &amp; Dokumen Resmi
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold text-[#024425] mt-0.5">
                                    Rencana Aksi Daerah (RAD) &amp; Laporan Capaian SDGs
                                </h3>
                                <p class="text-xs sm:text-sm text-slate-600 mt-1 leading-relaxed">
                                    Pelaksanaan Tujuan Pembangunan Berkelanjutan di Kabupaten Pringsewu berpedoman pada <strong>Peraturan Bupati Pringsewu Nomor 23 Tahun 2022</strong> tentang Pelaksanaan Rencana Aksi Daerah Tujuan Pembangunan Berkelanjutan (RAD TPB/SDGs) Kabupaten Pringsewu Tahun 2022–2026.
                                </p>
                            </div>

                            <div class="divide-y divide-slate-100 border border-slate-200/80 rounded-md overflow-hidden">
                                <div class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-white hover:bg-slate-50/70">
                                    <div class="space-y-0.5">
                                        <span class="text-[10px] font-bold uppercase text-[#006c3a]">Regulasi Daerah</span>
                                        <h4 class="text-xs sm:text-sm font-bold text-slate-900">
                                            Peraturan Bupati Pringsewu Nomor 23 Tahun 2022 tentang RAD TPB/SDGs 2022–2026
                                        </h4>
                                        <p class="text-[11px] text-slate-500">
                                            Pedoman integrasi target, matriks program OPD, dan evaluasi tahunan TPB/SDGs Kabupaten Pringsewu.
                                        </p>
                                    </div>
                                    <Link
                                        href="/dokumen/perencanaan"
                                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shrink-0 self-start sm:self-center"
                                    >
                                        <FileText class="w-3.5 h-3.5" />
                                        <span>Lihat Dokumen Perencanaan</span>
                                    </Link>
                                </div>

                                <div class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-white hover:bg-slate-50/70">
                                    <div class="space-y-0.5">
                                        <span class="text-[10px] font-bold uppercase text-[#006c3a]">Dashboard Capaian Makro</span>
                                        <h4 class="text-xs sm:text-sm font-bold text-slate-900">
                                            Indikator Makro &amp; Tren Capaian Pembangunan Daerah Kabupaten Pringsewu
                                        </h4>
                                        <p class="text-[11px] text-slate-500">
                                            Grafik tren IPM, kemiskinan, pertumbuhan ekonomi, TPT, dan ketimpangan (Gini Ratio) 2020–2025.
                                        </p>
                                    </div>
                                    <Link
                                        href="/capaian-pembangunan"
                                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm border border-[#024425] text-[#024425] hover:bg-emerald-50 text-xs font-bold shrink-0 self-start sm:self-center"
                                    >
                                        <Compass class="w-3.5 h-3.5" />
                                        <span>Buka Capaian Pembangunan</span>
                                    </Link>
                                </div>
                            </div>
                        </div>
                    </template>
                </div>
            </div>
        </section>

        <!-- MODAL DETAIL TUJUAN SDGs (Header Tapis x Tugu Gajah + Warna Resmi Tujuan SDGs) -->
        <Teleport to="body">
            <div
                v-if="selectedGoal"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="selectedGoal = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-2xl overflow-hidden flex flex-col max-h-[90vh]">
                    <!-- Header with Tapis x Gajah + Official SDGs Color Overlay -->
                    <div
                        class="relative px-6 py-5 text-white overflow-hidden"
                        :style="{ backgroundColor: selectedGoal.color_hex }"
                    >
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-25 mix-blend-luminosity pointer-events-none"
                            aria-hidden="true"
                        />
                        <div
                            class="absolute inset-0 bg-gradient-to-r from-black/55 via-black/30 to-black/15 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="relative z-10 flex items-start justify-between gap-4">
                            <div class="space-y-1">
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class="px-2 py-0.5 rounded-xs bg-white/20 backdrop-blur-xs text-[10px] font-extrabold uppercase tracking-wider">
                                        SDGs Tujuan {{ selectedGoal.goal_number }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-white/15 text-[10px] font-bold">
                                        {{ pillarMeta[selectedGoal.pillar]?.label || selectedGoal.pillar }}
                                    </span>
                                    <span v-if="selectedGoal.is_priority" class="px-2 py-0.5 rounded-xs bg-amber-400 text-slate-950 text-[10px] font-extrabold">
                                        Fokus Prioritas
                                    </span>
                                </div>
                                <h3 class="text-lg sm:text-xl font-extrabold leading-snug">
                                    {{ selectedGoal.title }}
                                </h3>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-sm bg-black/30 hover:bg-black/50 text-white cursor-pointer shrink-0"
                                aria-label="Tutup modal"
                                @click="selectedGoal = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <!-- Modal Body -->
                    <div class="p-6 overflow-y-auto space-y-5">
                        <!-- Progress Comparison -->
                        <div class="grid grid-cols-3 gap-3">
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Realisasi ({{ selectedGoal.data_year }})</span>
                                <span class="text-lg font-extrabold text-[#024425] tabular-nums">{{ selectedGoal.achieved_percent }}%</span>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Target RAD</span>
                                <span class="text-lg font-extrabold text-slate-800 tabular-nums">{{ selectedGoal.target_percent }}%</span>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Indikator RAD</span>
                                <span class="text-lg font-extrabold text-[#006c3a] tabular-nums">
                                    {{ selectedGoal.indicators_achieved }}/{{ selectedGoal.indicators_count }}
                                </span>
                            </div>
                        </div>

                        <div class="space-y-1.5">
                            <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Ringkasan Capaian Daerah
                            </span>
                            <p class="text-xs sm:text-sm text-slate-700 leading-relaxed">
                                {{ selectedGoal.summary }}
                            </p>
                        </div>

                        <div v-if="parseProgramList(selectedGoal.priority_programs).length > 0" class="space-y-2">
                            <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Program Aksi &amp; Intervensi Daerah
                            </span>
                            <ul class="space-y-1.5">
                                <li
                                    v-for="(prog, i) in parseProgramList(selectedGoal.priority_programs)"
                                    :key="i"
                                    class="flex items-start gap-2 text-xs sm:text-sm text-slate-700 bg-emerald-50/50 border border-emerald-100 rounded-sm px-3 py-2"
                                >
                                    <Target class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                                    <span>{{ prog }}</span>
                                </li>
                            </ul>
                        </div>

                        <div class="rounded-sm bg-slate-50 border border-slate-200/80 px-4 py-3 flex items-center gap-2.5">
                            <Building2 class="w-4 h-4 text-[#024425] shrink-0" />
                            <div>
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Perangkat Daerah Pengampu</span>
                                <span class="text-xs font-bold text-slate-800">{{ selectedGoal.lead_opd }}</span>
                            </div>
                        </div>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end">
                        <button
                            type="button"
                            class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="selectedGoal = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

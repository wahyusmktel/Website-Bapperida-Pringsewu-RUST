<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    ClipboardCheck,
    BarChart3,
    Layers,
    BookOpen,
    Newspaper,
    GraduationCap,
    HeartPulse,
    Droplets,
    Building2,
    ShieldAlert,
    HandHeart,
    CheckCircle2,
    ArrowRight,
    Calendar,
    X,
    FileText,
    Search,
    PlayCircle,
    Image as ImageIcon,
    ZoomIn,
} from 'lucide-vue-next';

interface SpmSectorItem {
    id: string;
    sector_code: string;
    title: string;
    accent_color: string;
    achieved_percent: number;
    target_percent: number;
    mutu_percent: number;
    penerima_percent: number;
    data_year: number;
    lead_opd: string;
    summary: string;
    service_types: string | null;
    sort_order: number;
}

interface SpmTrendItem {
    id: string;
    year: number;
    average_index: number;
    target_index: number;
    category_label: string;
    notes: string | null;
}

interface SpmNewsItem {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    featured_image: string | null;
    published_at: string;
}

interface SpmMediaItem {
    id: string;
    media_type: 'video' | 'photo' | string;
    sector_code: string;
    title: string;
    caption: string | null;
    youtube_url: string | null;
    image_path: string | null;
    sort_order: number;
}

interface Props {
    sectors: SpmSectorItem[];
    trends: SpmTrendItem[];
    media?: SpmMediaItem[];
    spmNews: SpmNewsItem[];
}

const props = defineProps<Props>();

type SectionTab = 'ringkasan' | 'capaian' | 'tahapan' | 'galeri' | 'regulasi' | 'berita';
const activeSection = ref<SectionTab>('ringkasan');
const searchQuery = ref('');
const selectedSector = ref<SpmSectorItem | null>(null);
const lightboxPhoto = ref<SpmMediaItem | null>(null);

const videos = computed(() => (props.media ?? []).filter((m) => m.media_type === 'video'));
const photos = computed(() => (props.media ?? []).filter((m) => m.media_type === 'photo'));
const activeVideoIndex = ref(0);
const activeVideo = computed(() => videos.value[activeVideoIndex.value] ?? videos.value[0] ?? null);

const toYoutubeEmbed = (raw?: string | null): string | null => {
    if (!raw) return null;
    try {
        const u = new URL(raw.startsWith('http') ? raw : `https://${raw}`);
        const host = u.hostname.toLowerCase().replace(/^www\./, '');
        let id = '';
        if (host === 'youtu.be') {
            id = u.pathname.split('/').filter(Boolean)[0] ?? '';
        } else if (u.pathname.startsWith('/embed/')) {
            id = u.pathname.split('/').filter(Boolean)[1] ?? '';
        } else if (u.pathname.startsWith('/shorts/')) {
            id = u.pathname.split('/').filter(Boolean)[1] ?? '';
        } else {
            id = u.searchParams.get('v') ?? '';
        }
        return /^[a-zA-Z0-9_-]{6,20}$/.test(id) ? `https://www.youtube.com/embed/${id}` : null;
    } catch {
        return null;
    }
};

const sectionMenus: { key: SectionTab; label: string; icon: typeof ClipboardCheck }[] = [
    { key: 'ringkasan', label: 'Ringkasan SPM', icon: ClipboardCheck },
    { key: 'capaian', label: 'Capaian 6 Bidang', icon: BarChart3 },
    { key: 'tahapan', label: 'Tahapan & Monitoring', icon: Layers },
    { key: 'galeri', label: 'Galeri Foto & Video', icon: PlayCircle },
    { key: 'regulasi', label: 'Peraturan & Panduan', icon: BookOpen },
    { key: 'berita', label: 'Berita & Publikasi', icon: Newspaper },
];

const sectorIcon = (code: string) => {
    switch (code) {
        case 'pendidikan':
            return GraduationCap;
        case 'kesehatan':
            return HeartPulse;
        case 'pu':
            return Droplets;
        case 'perumahan':
            return Building2;
        case 'trantibumlinmas':
            return ShieldAlert;
        case 'sosial':
            return HandHeart;
        default:
            return ClipboardCheck;
    }
};

const latestTrend = computed(() => props.trends[props.trends.length - 1] ?? null);

const overallIndex = computed(() => {
    if (props.sectors.length === 0) return latestTrend.value?.average_index ?? 0;
    const avg = props.sectors.reduce((acc, s) => acc + s.achieved_percent, 0) / props.sectors.length;
    return Number(avg.toFixed(1));
});

const statusCategory = (val: number) => {
    if (val >= 95) return { label: 'Tuntas Paripurna', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' };
    if (val >= 90) return { label: 'Tuntas Utama', cls: 'bg-emerald-50 text-[#006c3a] border-emerald-200' };
    if (val >= 80) return { label: 'Tuntas Madya', cls: 'bg-sky-50 text-sky-900 border-sky-200' };
    return { label: 'Tuntas Muda', cls: 'bg-amber-50 text-amber-900 border-amber-200' };
};

// SVG Donut Ring
const ringR = 58;
const ringC = 2 * Math.PI * ringR;
const ringOffset = computed(() => ringC * (1 - Math.min(100, Math.max(0, overallIndex.value)) / 100));

const filteredSectors = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return props.sectors;
    return props.sectors.filter(
        (s) =>
            s.title.toLowerCase().includes(q) ||
            s.lead_opd.toLowerCase().includes(q) ||
            s.summary.toLowerCase().includes(q)
    );
});

const parseServices = (raw?: string | null): string[] => {
    if (!raw) return [];
    return raw
        .split(/[;\n]+/)
        .map((s) => s.trim())
        .filter(Boolean);
};

const fourStages = [
    {
        step: 'Tahap 1',
        title: 'Pengumpulan Data Penerima Layanan',
        desc: 'Pendataan warga negara penerima layanan dasar (by name by address) serta inventarisasi ketersediaan sarana, prasarana, dan SDM pada 6 OPD pengampu SPM.',
    },
    {
        step: 'Tahap 2',
        title: 'Penghitungan Kebutuhan Pemenuhan',
        desc: 'Menghitung selisih antara jumlah warga negara yang berhak menerima layanan dasar dengan kapasitas layanan yang tersedia saat ini berikut kebutuhan anggarannya.',
    },
    {
        step: 'Tahap 3',
        title: 'Penyusunan Rencana Pemenuhan SPM',
        desc: 'Integrasi target pemenuhan pelayanan dasar ke dalam RPJMD, RKPD, KUA-PPAS, Renstra, dan Renja Perangkat Daerah melalui koordinasi BAPPERIDA.',
    },
    {
        step: 'Tahap 4',
        title: 'Pelaksanaan & Pelaporan e-SPM',
        desc: 'Pelaksanaan pemenuhan mutu & penerima layanan dasar secara berkelanjutan serta pelaporan triwulanan/tahunan melalui aplikasi e-SPM Kemendagri.',
    },
];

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
</script>

<template>
    <Head>
        <title>Standar Pelayanan Minimal (SPM) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Informasi penerapan dan capaian Standar Pelayanan Minimal (SPM) 6 Bidang Urusan Wajib Pelayanan Dasar Kabupaten Pringsewu sesuai PP No. 2/2018 dan Permendagri No. 59/2021."
        />
        <meta property="og:title" content="Standar Pelayanan Minimal (SPM) - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pantau capaian SPM Bidang Pendidikan, Kesehatan, Pekerjaan Umum, Perumahan Rakyat, Trantibumlinmas, dan Sosial Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Standar Pelayanan Minimal (SPM)">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Standar Pelayanan Minimal (SPM)</span>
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
                            <ClipboardCheck class="w-3.5 h-3.5" />
                            <span>Urusan Wajib Pelayanan Dasar</span>
                        </span>
                        <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-bold text-[#024425]">
                            Permendagri No. 59 Tahun 2021
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Standar Pelayanan Minimal (SPM) Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Pemantauan penerapan dan pencapaian 6 Bidang Pelayanan Dasar wajib Pemerintah Kabupaten Pringsewu untuk menjamin terpenuhinya hak dasar setiap warga negara secara berkualitas dan merata.
                    </p>
                </div>

                <!-- 4 KPI Cards -->
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 shrink-0">
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Indeks SPM {{ latestTrend?.year ?? 2025 }}</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">{{ overallIndex }}%</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Predikat Daerah</span>
                        <span class="block text-sm font-extrabold text-[#006c3a] mt-0.5">
                            {{ latestTrend?.category_label || statusCategory(overallIndex).label }}
                        </span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Bidang Wajib</span>
                        <span class="block text-lg font-extrabold text-[#024425] tabular-nums">{{ sectors.length }} Bidang</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Target Nasional</span>
                        <span class="block text-lg font-extrabold text-amber-700 tabular-nums">100%</span>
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
                            Menu SPM Daerah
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

                    <!-- Quick Cross-link -->
                    <div class="hidden lg:block bg-[#024425] text-white rounded-md p-4 space-y-2.5">
                        <span class="text-[11px] font-bold uppercase tracking-wider text-emerald-300">
                            Integrasi Perencanaan
                        </span>
                        <p class="text-xs text-emerald-50/90 leading-relaxed">
                            Seluruh target pemenuhan 6 Bidang SPM diprioritaskan penganggarannya pada RKPD &amp; APBD Kabupaten Pringsewu setiap tahun.
                        </p>
                        <Link
                            href="/dokumen/perencanaan"
                            class="inline-flex items-center gap-1.5 text-xs font-bold text-emerald-300 hover:text-white pt-1"
                        >
                            <span>Unduh Dokumen RKPD / RPJMD</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </aside>

                <!-- Main Content -->
                <div class="lg:col-span-9 space-y-6">
                    <!-- TAB 1: RINGKASAN SPM -->
                    <template v-if="activeSection === 'ringkasan'">
                        <!-- Donut Gauge + Multi-Year Trend Bars -->
                        <div class="grid grid-cols-1 md:grid-cols-12 gap-5">
                            <div class="md:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 flex flex-col items-center justify-center text-center">
                                <span class="text-[11px] font-extrabold uppercase tracking-wider text-slate-400">
                                    Rata-rata Indeks Pencapaian SPM
                                </span>
                                <div class="relative w-36 h-36 my-3 flex items-center justify-center">
                                    <svg class="w-36 h-36 -rotate-90" viewBox="0 0 140 140" aria-hidden="true">
                                        <circle cx="70" cy="70" :r="ringR" fill="none" stroke="#e2e8f0" stroke-width="13" />
                                        <circle
                                            cx="70"
                                            cy="70"
                                            :r="ringR"
                                            fill="none"
                                            stroke="#006c3a"
                                            stroke-width="13"
                                            stroke-linecap="round"
                                            :stroke-dasharray="ringC"
                                            :stroke-dashoffset="ringOffset"
                                            class="transition-all duration-700"
                                        />
                                    </svg>
                                    <div class="absolute inset-0 flex flex-col items-center justify-center">
                                        <span class="text-2xl font-extrabold text-[#024425] tabular-nums">{{ overallIndex }}%</span>
                                        <span class="text-[10px] font-bold text-[#006c3a]">
                                            {{ statusCategory(overallIndex).label }}
                                        </span>
                                    </div>
                                </div>
                                <p class="text-[11px] text-slate-500">
                                    Dihitung dari Indeks Mutu Layanan &amp; Indeks Penerima Layanan pada {{ sectors.length }} Bidang Wajib.
                                </p>
                            </div>

                            <!-- Tren Indeks SPM Multi-Tahun -->
                            <div class="md:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                                <div class="pb-2 border-b border-slate-100">
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Progres Indeks Pencapaian SPM ({{ trends[0]?.year ?? 2021 }} – {{ latestTrend?.year ?? 2025 }})
                                    </h3>
                                    <p class="text-[11px] text-slate-500">
                                        Perkembangan indeks rata-rata penerapan pelayanan dasar Kabupaten Pringsewu.
                                    </p>
                                </div>

                                <div class="space-y-3">
                                    <div v-for="tr in trends" :key="tr.id" class="space-y-1">
                                        <div class="flex items-center justify-between text-xs">
                                            <span class="font-bold text-slate-800">
                                                Tahun {{ tr.year }}
                                                <span class="ml-1.5 px-1.5 py-0.5 rounded-xs bg-emerald-50 text-[#024425] text-[10px] font-bold">
                                                    {{ tr.category_label }}
                                                </span>
                                            </span>
                                            <span class="font-extrabold text-[#024425] tabular-nums">
                                                {{ tr.average_index }}%
                                                <span class="text-[10px] font-semibold text-slate-400">/ Target {{ tr.target_index }}%</span>
                                            </span>
                                        </div>
                                        <div class="h-2.5 rounded-xs bg-slate-100 overflow-hidden">
                                            <div
                                                class="h-full rounded-xs bg-gradient-to-r from-[#024425] to-[#006c3a] transition-all duration-500"
                                                :style="{ width: `${tr.average_index}%` }"
                                            />
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <!-- 6 Kartu Bidang Urusan Wajib Pelayanan Dasar -->
                        <div class="space-y-3">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
                                <div>
                                    <h3 class="text-base font-extrabold text-[#024425]">
                                        Capaian 6 Bidang Pelayanan Dasar SPM
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Klik salah satu bidang untuk melihat rincian jenis layanan dasar, indeks mutu, dan perangkat daerah pengampu.
                                    </p>
                                </div>
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-4">
                                <article
                                    v-for="s in sectors"
                                    :key="s.id"
                                    class="group bg-white rounded-md border border-slate-200/90 shadow-2xs hover:shadow-md transition-all overflow-hidden cursor-pointer flex flex-col justify-between"
                                    @click="selectedSector = s"
                                >
                                    <div class="p-4 space-y-3">
                                        <div class="flex items-start justify-between gap-3">
                                            <div
                                                class="w-10 h-10 rounded-sm text-white flex items-center justify-center shrink-0"
                                                :style="{ backgroundColor: s.accent_color || '#024425' }"
                                            >
                                                <component :is="sectorIcon(s.sector_code)" class="w-5 h-5" />
                                            </div>
                                            <div class="text-right">
                                                <span class="block text-xl font-extrabold text-[#024425] tabular-nums leading-none">
                                                    {{ s.achieved_percent }}%
                                                </span>
                                                <span class="text-[10px] font-semibold text-slate-400">
                                                    Target {{ s.target_percent }}%
                                                </span>
                                            </div>
                                        </div>

                                        <div>
                                            <h4 class="text-sm font-extrabold text-slate-900 group-hover:text-[#024425]">
                                                {{ s.title }}
                                            </h4>
                                            <p class="text-[11px] text-slate-500 mt-1 line-clamp-2 leading-relaxed">
                                                {{ s.summary }}
                                            </p>
                                        </div>
                                    </div>

                                    <div class="px-4 pb-4 space-y-2">
                                        <div class="h-2 rounded-xs bg-slate-100 overflow-hidden">
                                            <div
                                                class="h-full rounded-xs"
                                                :style="{ width: `${s.achieved_percent}%`, backgroundColor: s.accent_color || '#006c3a' }"
                                            />
                                        </div>
                                        <div class="flex items-center justify-between text-[10px] text-slate-500">
                                            <span>Mutu {{ s.mutu_percent }}% • Penerima {{ s.penerima_percent }}%</span>
                                            <span class="font-bold text-[#024425] group-hover:underline">Detail →</span>
                                        </div>
                                    </div>
                                </article>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 2: MATRIKS CAPAIAN 6 BIDANG -->
                    <template v-else-if="activeSection === 'capaian'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                            <div class="px-5 py-4 border-b border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div>
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        Matriks Evaluasi Capaian SPM per Bidang Urusan
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Perbandingan Indeks Pencapaian, Mutu Layanan, dan Penerima Layanan Dasar Kabupaten Pringsewu.
                                    </p>
                                </div>
                                <div class="relative w-full sm:w-60">
                                    <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                    <input
                                        v-model="searchQuery"
                                        type="text"
                                        placeholder="Cari bidang atau OPD..."
                                        class="w-full pl-8 pr-3 py-1.5 rounded-sm border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                                    />
                                </div>
                            </div>

                            <div class="overflow-x-auto">
                                <table class="w-full text-left border-collapse">
                                    <thead>
                                        <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                            <th class="px-4 py-3">Bidang Pelayanan Dasar</th>
                                            <th class="px-4 py-3 text-right">Capaian</th>
                                            <th class="px-4 py-3 text-right">Mutu</th>
                                            <th class="px-4 py-3 text-right">Penerima</th>
                                            <th class="px-4 py-3">Predikat</th>
                                            <th class="px-4 py-3">OPD Pengampu</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-slate-100 text-xs">
                                        <tr
                                            v-for="s in filteredSectors"
                                            :key="`row-${s.id}`"
                                            class="hover:bg-emerald-50/40 cursor-pointer"
                                            @click="selectedSector = s"
                                        >
                                            <td class="px-4 py-3 font-bold text-slate-900">{{ s.title }}</td>
                                            <td class="px-4 py-3 text-right font-extrabold text-[#024425] tabular-nums">
                                                {{ s.achieved_percent }}%
                                            </td>
                                            <td class="px-4 py-3 text-right tabular-nums text-slate-700">{{ s.mutu_percent }}%</td>
                                            <td class="px-4 py-3 text-right tabular-nums text-slate-700">{{ s.penerima_percent }}%</td>
                                            <td class="px-4 py-3 whitespace-nowrap">
                                                <span
                                                    class="px-2 py-0.5 rounded-xs border text-[10px] font-bold"
                                                    :class="statusCategory(s.achieved_percent).cls"
                                                >
                                                    {{ statusCategory(s.achieved_percent).label }}
                                                </span>
                                            </td>
                                            <td class="px-4 py-3 text-[11px] text-slate-600">{{ s.lead_opd }}</td>
                                        </tr>
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 3: TAHAPAN & MONITORING -->
                    <template v-else-if="activeSection === 'tahapan'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                            <div>
                                <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                    Mekanisme Penerapan Permendagri 59/2021
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold text-[#024425] mt-0.5">
                                    4 Tahapan Penerapan &amp; Monitoring SPM Daerah
                                </h3>
                                <p class="text-xs sm:text-sm text-slate-600 mt-1">
                                    Tim Penerapan SPM Kabupaten Pringsewu mengoordinasikan siklus perencanaan, pemenuhan, hingga evaluasi triwulanan di 6 Perangkat Daerah pengampu.
                                </p>
                            </div>

                            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                                <div
                                    v-for="(st, i) in fourStages"
                                    :key="i"
                                    class="rounded-md border border-slate-200/90 bg-slate-50/50 p-4 space-y-2 border-t-2 border-t-[#024425]"
                                >
                                    <span class="inline-block px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold uppercase">
                                        {{ st.step }}
                                    </span>
                                    <h4 class="text-sm font-extrabold text-slate-900">{{ st.title }}</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">{{ st.desc }}</p>
                                </div>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 4: GALERI FOTO & VIDEO KEGIATAN SPM -->
                    <template v-else-if="activeSection === 'galeri'">
                        <div class="space-y-6">
                            <!-- Galeri Video YouTube -->
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                                    <div>
                                        <span class="inline-flex items-center gap-1.5 text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                            <PlayCircle class="w-3.5 h-3.5" /> Dokumentasi Video Kegiatan SPM
                                        </span>
                                        <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                            Galeri Video Pelaksanaan SPM Kabupaten Pringsewu
                                        </h3>
                                    </div>
                                </div>

                                <div v-if="activeVideo && toYoutubeEmbed(activeVideo.youtube_url)" class="grid grid-cols-1 lg:grid-cols-12 gap-4">
                                    <div class="lg:col-span-8 space-y-2">
                                        <div class="aspect-video w-full rounded-sm overflow-hidden bg-slate-900 border border-slate-200">
                                            <iframe
                                                :src="toYoutubeEmbed(activeVideo.youtube_url)!"
                                                :title="activeVideo.title"
                                                class="w-full h-full"
                                                frameborder="0"
                                                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                                                allowfullscreen
                                            />
                                        </div>
                                        <div>
                                            <h4 class="text-sm font-extrabold text-slate-900">{{ activeVideo.title }}</h4>
                                            <p v-if="activeVideo.caption" class="text-xs text-slate-500 mt-0.5">{{ activeVideo.caption }}</p>
                                        </div>
                                    </div>
                                    <div class="lg:col-span-4 space-y-2">
                                        <span class="block text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                            Daftar Putar Video ({{ videos.length }})
                                        </span>
                                        <button
                                            v-for="(v, idx) in videos"
                                            :key="v.id"
                                            type="button"
                                            :class="[
                                                activeVideoIndex === idx
                                                    ? 'bg-emerald-50 border-[#024425] text-[#024425]'
                                                    : 'bg-slate-50 border-slate-200 text-slate-700 hover:bg-slate-100',
                                                'w-full text-left p-3 rounded-sm border transition-colors cursor-pointer space-y-0.5',
                                            ]"
                                            @click="activeVideoIndex = idx"
                                        >
                                            <span class="inline-flex items-center gap-1 text-[10px] font-bold uppercase text-[#006c3a]">
                                                <PlayCircle class="w-3 h-3" /> Video {{ idx + 1 }}
                                            </span>
                                            <div class="text-xs font-bold line-clamp-2">{{ v.title }}</div>
                                        </button>
                                    </div>
                                </div>
                                <p v-else class="text-xs text-slate-500 py-4 text-center">
                                    Belum ada video kegiatan SPM yang dipublikasikan.
                                </p>
                            </div>

                            <!-- Galeri Foto Dokumentasi SPM (Lightbox) -->
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                                <div class="pb-2 border-b border-slate-100">
                                    <span class="inline-flex items-center gap-1.5 text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                        <ImageIcon class="w-3.5 h-3.5" /> Dokumentasi Lapangan
                                    </span>
                                    <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                        Galeri Foto Kegiatan &amp; Monitoring SPM ({{ photos.length }})
                                    </h3>
                                </div>

                                <div v-if="photos.length > 0" class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                                    <figure
                                        v-for="ph in photos"
                                        :key="ph.id"
                                        class="group rounded-sm overflow-hidden border border-slate-200/90 bg-slate-50 cursor-pointer"
                                        @click="lightboxPhoto = ph"
                                    >
                                        <div class="relative aspect-[16/10] bg-slate-200 overflow-hidden">
                                            <img
                                                v-if="ph.image_path"
                                                :src="ph.image_path"
                                                :alt="ph.title"
                                                class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                                            />
                                            <div class="absolute inset-0 bg-slate-950/0 group-hover:bg-slate-950/35 transition-colors flex items-center justify-center">
                                                <ZoomIn class="w-7 h-7 text-white opacity-0 group-hover:opacity-100 transition-opacity" />
                                            </div>
                                        </div>
                                        <figcaption class="p-3 space-y-0.5 bg-white">
                                            <h4 class="text-xs font-extrabold text-slate-900 line-clamp-1">{{ ph.title }}</h4>
                                            <p v-if="ph.caption" class="text-[11px] text-slate-500 line-clamp-2">{{ ph.caption }}</p>
                                        </figcaption>
                                    </figure>
                                </div>
                                <p v-else class="text-xs text-slate-500 py-4 text-center">
                                    Belum ada foto dokumentasi kegiatan SPM.
                                </p>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 5: PERATURAN & PANDUAN -->
                    <template v-else-if="activeSection === 'regulasi'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                            <div>
                                <h3 class="text-base font-extrabold text-[#024425]">
                                    Landasan Hukum &amp; Pedoman Penerapan SPM
                                </h3>
                                <p class="text-xs sm:text-sm text-slate-600 mt-1">
                                    Acuan regulasi nasional dan daerah dalam penyelenggaraan 6 urusan wajib pelayanan dasar.
                                </p>
                            </div>

                            <div class="divide-y divide-slate-100 border border-slate-200/80 rounded-md overflow-hidden">
                                <div class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                    <div>
                                        <span class="text-[10px] font-bold uppercase text-[#006c3a]">Peraturan Pemerintah</span>
                                        <h4 class="text-xs sm:text-sm font-bold text-slate-900">
                                            PP Nomor 2 Tahun 2018 tentang Standar Pelayanan Minimal
                                        </h4>
                                        <p class="text-[11px] text-slate-500">
                                            Menetapkan 6 jenis urusan wajib pelayanan dasar dan hak dasar warga negara atas pelayanan minimal.
                                        </p>
                                    </div>
                                </div>
                                <div class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                    <div>
                                        <span class="text-[10px] font-bold uppercase text-[#006c3a]">Permendagri</span>
                                        <h4 class="text-xs sm:text-sm font-bold text-slate-900">
                                            Permendagri Nomor 59 Tahun 2021 tentang Penerapan Standar Pelayanan Minimal
                                        </h4>
                                        <p class="text-[11px] text-slate-500">
                                            Mengatur 4 tahapan penerapan, formula Indeks Pencapaian SPM (Mutu &amp; Penerima), dan pelaporan berkala e-SPM.
                                        </p>
                                    </div>
                                </div>
                                <div class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-emerald-50/40">
                                    <div>
                                        <span class="text-[10px] font-bold uppercase text-[#006c3a]">Dokumen Daerah</span>
                                        <h4 class="text-xs sm:text-sm font-bold text-slate-900">
                                            Integrasi Target SPM dalam RKPD &amp; Laporan Kinerja (LAKIP) Pringsewu
                                        </h4>
                                    </div>
                                    <Link
                                        href="/dokumen/perencanaan"
                                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shrink-0 self-start sm:self-center"
                                    >
                                        <FileText class="w-3.5 h-3.5" />
                                        <span>Buka Dokumen Perencanaan</span>
                                    </Link>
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
                                        Warta &amp; Publikasi Pelayanan Dasar Daerah
                                    </h3>
                                    <p class="text-xs text-slate-500">
                                        Informasi terkini pelaksanaan koordinasi, monitoring, dan evaluasi SPM Kabupaten Pringsewu.
                                    </p>
                                </div>
                                <Link
                                    href="/berita"
                                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shrink-0 self-start sm:self-center"
                                >
                                    <span>Lihat Semua Berita</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </Link>
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                                <Link
                                    v-for="n in spmNews"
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

        <!-- MODAL DETAIL BIDANG SPM -->
        <Teleport to="body">
            <div
                v-if="selectedSector"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="selectedSector = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-2xl overflow-hidden flex flex-col max-h-[90vh]">
                    <div
                        class="relative px-6 py-5 text-white overflow-hidden"
                        :style="{ backgroundColor: selectedSector.accent_color || '#024425' }"
                    >
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-25 mix-blend-luminosity pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="absolute inset-0 bg-gradient-to-r from-black/55 via-black/30 to-black/15 pointer-events-none" aria-hidden="true" />
                        <div class="relative z-10 flex items-start justify-between gap-4">
                            <div class="space-y-1">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/20 text-[10px] font-extrabold uppercase tracking-wider">
                                    SPM Pelayanan Dasar • Tahun {{ selectedSector.data_year }}
                                </span>
                                <h3 class="text-lg sm:text-xl font-extrabold leading-snug">{{ selectedSector.title }}</h3>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-sm bg-black/30 hover:bg-black/50 text-white cursor-pointer shrink-0"
                                aria-label="Tutup modal"
                                @click="selectedSector = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-6 overflow-y-auto space-y-5">
                        <div class="grid grid-cols-3 gap-3">
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Indeks SPM</span>
                                <span class="text-lg font-extrabold text-[#024425] tabular-nums">{{ selectedSector.achieved_percent }}%</span>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Mutu Layanan</span>
                                <span class="text-lg font-extrabold text-[#006c3a] tabular-nums">{{ selectedSector.mutu_percent }}%</span>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Penerima Layanan</span>
                                <span class="text-lg font-extrabold text-slate-800 tabular-nums">{{ selectedSector.penerima_percent }}%</span>
                            </div>
                        </div>

                        <div class="space-y-1.5">
                            <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">Ringkasan Urusan Wajib</span>
                            <p class="text-xs sm:text-sm text-slate-700 leading-relaxed">{{ selectedSector.summary }}</p>
                        </div>

                        <div v-if="parseServices(selectedSector.service_types).length > 0" class="space-y-2">
                            <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Jenis Pelayanan Dasar (Permendagri 59/2021)
                            </span>
                            <ul class="space-y-1.5">
                                <li
                                    v-for="(svc, i) in parseServices(selectedSector.service_types)"
                                    :key="i"
                                    class="flex items-start gap-2 text-xs sm:text-sm text-slate-700 bg-emerald-50/50 border border-emerald-100 rounded-sm px-3 py-2"
                                >
                                    <CheckCircle2 class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                                    <span>{{ svc }}</span>
                                </li>
                            </ul>
                        </div>

                        <div class="rounded-sm bg-slate-50 border border-slate-200/80 px-4 py-3 flex items-center gap-2.5">
                            <Building2 class="w-4 h-4 text-[#024425] shrink-0" />
                            <div>
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Perangkat Daerah Pengampu</span>
                                <span class="text-xs font-bold text-slate-800">{{ selectedSector.lead_opd }}</span>
                            </div>
                        </div>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end">
                        <button
                            type="button"
                            class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="selectedSector = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>

            <!-- LIGHTBOX FOTO GALERI SPM -->
            <div
                v-if="lightboxPhoto"
                class="fixed inset-0 z-[110] bg-slate-950/85 backdrop-blur-xs flex items-center justify-center p-4"
                @click.self="lightboxPhoto = null"
            >
                <div class="relative max-w-4xl w-full bg-white rounded-md overflow-hidden shadow-2xl">
                    <button
                        type="button"
                        class="absolute top-3 right-3 z-10 p-2 rounded-sm bg-slate-950/70 hover:bg-slate-950 text-white cursor-pointer"
                        aria-label="Tutup foto"
                        @click="lightboxPhoto = null"
                    >
                        <X class="w-4 h-4" />
                    </button>
                    <img
                        v-if="lightboxPhoto.image_path"
                        :src="lightboxPhoto.image_path"
                        :alt="lightboxPhoto.title"
                        class="w-full max-h-[75vh] object-contain bg-slate-950"
                    />
                    <div class="p-4 bg-white">
                        <h4 class="text-sm font-extrabold text-[#024425]">{{ lightboxPhoto.title }}</h4>
                        <p v-if="lightboxPhoto.caption" class="text-xs text-slate-600 mt-0.5">{{ lightboxPhoto.caption }}</p>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

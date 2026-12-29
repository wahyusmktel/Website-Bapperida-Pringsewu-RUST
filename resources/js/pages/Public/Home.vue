<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue';
import { Head, Link, router } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import HomeStatsShowcase, {
    type HomeStatsConfig,
    type DevelopmentTrendItem,
    type PovertyTrendItem,
    type StuntingTrendItem,
    type GisDistrictItem,
} from '@/components/HomeStatsShowcase.vue';
import {
    Search,
    FileText,
    Newspaper,
    Inbox,
    BarChart3,
    ArrowRight,
    Download,
    Calendar,
    Eye,
    ShieldCheck,
    Sparkles,
    CheckCircle2,
    ExternalLink,
    ChevronRight,
    ChevronLeft,
    TrendingUp,
    Award,
    Building2,
    Compass,
    MapPin,
    Clock,
    BookOpen,
    Loader2,
    X,
} from 'lucide-vue-next';

interface DocumentItem {
    id: string;
    title: string;
    slug: string;
    category_name: string;
    year: number;
    document_number: string;
    file_size: string;
    downloads_count: number;
}

interface CategoryItem {
    id: string;
    name: string;
    code: string;
    slug: string;
    color: string;
}

interface NewsItem {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    category_name: string;
    category_code: string;
    category_slug: string;
    featured_image: string | null;
    published_at: string;
    views_count: number;
}

interface AgendaHomeItem {
    id: string;
    title: string;
    slug: string;
    category: string;
    organizer: string;
    location: string;
    summary: string;
    start_at: string;
    end_at: string;
    status: 'ongoing' | 'upcoming' | 'completed' | string;
}

interface IndexItem {
    id: string;
    name: string;
    code: string;
    score: string;
    predicate: string;
    evaluator: string;
    year: number;
}

interface HeroSlideDb {
    id: string;
    tag: string;
    title: string;
    highlight: string;
    description: string;
    landmark: string;
    landmark_subtitle?: string | null;
    landmark_badge: string;
    image_path: string;
    primary_cta_label?: string | null;
    primary_cta_href?: string | null;
    secondary_cta_label?: string | null;
    secondary_cta_href?: string | null;
    quick_stat_label?: string | null;
    quick_stat_value?: string | null;
    quick_stat_desc?: string | null;
}

interface ShortcutMenuDb {
    id: string;
    title: string;
    subtitle?: string | null;
    icon_path: string;
    link_url: string;
    open_in_new_tab: boolean;
}

interface Props {
    heroSlides?: HeroSlideDb[];
    shortcuts?: ShortcutMenuDb[];
    featuredDocuments?: DocumentItem[];
    categories?: CategoryItem[];
    latestNews?: NewsItem[];
    upcomingAgendas?: AgendaHomeItem[];
    indexes?: IndexItem[];
    headOfficial?: {
        name: string;
        position: string;
        nip: string;
    } | null;
    homeStatsConfig?: HomeStatsConfig;
    developmentTrends?: DevelopmentTrendItem[];
    povertyTrends?: PovertyTrendItem[];
    stuntingTrends?: StuntingTrendItem[];
    gisDistricts?: GisDistrictItem[];
}

const props = defineProps<Props>();

interface LiveSearchItem {
    category: string;
    category_key: string;
    title: string;
    snippet: string;
    url: string;
    meta: string;
}

const heroSearchQuery = ref('');
const activeBidang = ref('semua');
const searchContainerRef = ref<HTMLElement | null>(null);
const liveResults = ref<LiveSearchItem[]>([]);
const liveTotal = ref(0);
const isSearchingLive = ref(false);
const isLiveDropdownOpen = ref(false);
const highlightedIdx = ref(-1);
let liveDebounceTimer: ReturnType<typeof setTimeout> | null = null;
let liveAbortCtrl: AbortController | null = null;

const escapeSearchHtml = (str: string) =>
    str
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');

const highlightLiveText = (text: string): string => {
    const safe = escapeSearchHtml(text || '');
    const terms = heroSearchQuery.value
        .trim()
        .split(/\s+/)
        .filter((t) => t.length >= 2)
        .map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    if (terms.length === 0) return safe;
    const rx = new RegExp(`(${terms.join('|')})`, 'gi');
    return safe.replace(rx, '<strong class="text-[#024425] bg-emerald-100/90 px-0.5 rounded-xs font-extrabold">$1</strong>');
};

watch(heroSearchQuery, (val) => {
    const q = val.trim();
    highlightedIdx.value = -1;
    if (liveDebounceTimer) clearTimeout(liveDebounceTimer);
    if (liveAbortCtrl) liveAbortCtrl.abort();

    if (q.length < 2) {
        liveResults.value = [];
        liveTotal.value = 0;
        isSearchingLive.value = false;
        isLiveDropdownOpen.value = false;
        return;
    }

    isSearchingLive.value = true;
    isLiveDropdownOpen.value = true;

    liveDebounceTimer = setTimeout(async () => {
        liveAbortCtrl = new AbortController();
        try {
            const res = await fetch(`/api/pencarian?q=${encodeURIComponent(q)}`, {
                headers: { Accept: 'application/json' },
                signal: liveAbortCtrl.signal,
            });
            if (!res.ok) throw new Error('search failed');
            const data = await res.json();
            liveResults.value = Array.isArray(data.results) ? data.results : [];
            liveTotal.value = Number(data.total || liveResults.value.length);
        } catch (err: any) {
            if (err?.name !== 'AbortError') {
                liveResults.value = [];
                liveTotal.value = 0;
            }
        } finally {
            isSearchingLive.value = false;
        }
    }, 220);
});

const goToFullSearch = () => {
    const q = heroSearchQuery.value.trim();
    if (!q) return;
    highlightedIdx.value = -1;
    isLiveDropdownOpen.value = false;
    router.get('/pencarian', { q });
};

const handleHeroSearch = () => {
    if (highlightedIdx.value >= 0 && liveResults.value[highlightedIdx.value]) {
        const picked = liveResults.value[highlightedIdx.value];
        highlightedIdx.value = -1;
        isLiveDropdownOpen.value = false;
        router.visit(picked.url);
        return;
    }
    goToFullSearch();
};

const handleHeroSearchKeydown = (e: KeyboardEvent) => {
    if (!isLiveDropdownOpen.value || liveResults.value.length === 0) return;
    if (e.key === 'ArrowDown') {
        e.preventDefault();
        highlightedIdx.value = (highlightedIdx.value + 1) % liveResults.value.length;
    } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        highlightedIdx.value =
            highlightedIdx.value <= 0 ? liveResults.value.length - 1 : highlightedIdx.value - 1;
    } else if (e.key === 'Escape') {
        isLiveDropdownOpen.value = false;
        highlightedIdx.value = -1;
    }
};

const handleOutsideSearchClick = (e: MouseEvent) => {
    if (searchContainerRef.value && !searchContainerRef.value.contains(e.target as Node)) {
        isLiveDropdownOpen.value = false;
    }
};

onMounted(() => {
    document.addEventListener('click', handleOutsideSearchClick);
});

onUnmounted(() => {
    document.removeEventListener('click', handleOutsideSearchClick);
    if (liveDebounceTimer) clearTimeout(liveDebounceTimer);
    if (liveAbortCtrl) liveAbortCtrl.abort();
});

const formatNewsDate = (raw: string): string => {
    try {
        const d = new Date(raw);
        if (Number.isNaN(d.getTime())) return raw;
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'long',
            year: 'numeric',
        }).format(d);
    } catch {
        return raw;
    }
};

const formatAgendaParts = (startIso: string, endIso: string) => {
    try {
        const s = new Date(startIso);
        const e = new Date(endIso);
        const day = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', day: '2-digit' }).format(s);
        const month = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', month: 'short' }).format(s).toUpperCase();
        const year = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', year: 'numeric' }).format(s);
        const timeStart = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', hour: '2-digit', minute: '2-digit', hour12: false }).format(s);
        const timeEnd = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', hour: '2-digit', minute: '2-digit', hour12: false }).format(e);
        return { day, month, year, timeRange: `${timeStart} – ${timeEnd} WIB` };
    } catch {
        return { day: '--', month: '---', year: '', timeRange: '' };
    }
};

const filteredNews = computed(() => {
    const list = props.latestNews ?? [];
    if (activeBidang.value === 'semua') {
        return list;
    }
    return list.filter((n) => n.category_slug === activeBidang.value);
});

const leadNews = computed(() => {
    return filteredNews.value.length > 0 ? filteredNews.value[0] : null;
});

const stackNews = computed(() => {
    return filteredNews.value.length > 1 ? filteredNews.value.slice(1, 5) : [];
});

const moreNews = computed(() => {
    return filteredNews.value.length > 5 ? filteredNews.value.slice(5, 10) : [];
});

const getIndexReportUrl = (code: string) => {
    const c = (code || '').toUpperCase();
    if (c === 'IID') return '/laporan/iid';
    if (c === 'IDSD') return '/laporan/idsd';
    if (c === 'IPKD') return '/laporan/ipkd';
    if (c === 'SAKIP' || c === 'LAKIP') return '/laporan/lakip';
    return '/laporan/iid';
};

const externalServices = [
    {
        name: 'Permohonan Data & Informasi',
        desc: 'Pengajuan data perencanaan & riset publik secara resmi.',
        href: '/layanan',
        icon: Inbox,
        color: 'teal',
        isInternal: true,
    },
    {
        name: 'Pengaduan SPAN-LAPOR!',
        desc: 'Saluran aspirasi dan pengaduan masyarakat nasional terintegrasi.',
        href: 'https://lapor.go.id/',
        icon: ShieldCheck,
        color: 'rose',
        isInternal: false,
    },
    {
        name: 'PPID Pringsewu',
        desc: 'Pejabat Pengelola Informasi dan Dokumentasi Kabupaten.',
        href: 'https://ppid.pringsewukab.go.id/',
        icon: FileText,
        color: 'blue',
        isInternal: false,
    },
    {
        name: 'Survei Kepuasan (IKM)',
        desc: 'Bantu kami meningkatkan kualitas layanan publik daerah.',
        href: '/layanan',
        icon: Sparkles,
        color: 'amber',
        isInternal: true,
    },
];

const integratedPortals = [
    { name: 'Satu Data Pringsewu', desc: 'Portal data statistik & geospasial terpadu', href: 'https://satudata.pringsewukab.go.id/' },
    { name: 'LPSE Pengadaan Barang/Jasa', desc: 'Layanan Pengadaan Secara Elektronik', href: 'https://lpse.pringsewukab.go.id/' },
    { name: 'e-Pajak Daerah', desc: 'Sistem informasi pengelolaan pendapatan daerah', href: 'https://epajak.pringsewukab.go.id/' },
    { name: 'CCTV Pantau Pringsewu', desc: 'Pemantauan titik lalu lintas & ruang publik', href: 'https://cctv.pringsewukab.go.id/' },
];

interface HeroSlide {
    id: number;
    tag: string;
    title: string;
    highlight: string;
    description: string;
    landmark: string;
    landmarkSubtitle: string;
    landmarkBadge: string;
    image: string;
    primaryCta: { label: string; href: string };
    secondaryCta: { label: string; href: string };
    quickStat: { label: string; value: string; desc: string };
}

const defaultSlides: HeroSlide[] = [
    {
        id: 1,
        tag: 'Pemerintah Kabupaten Pringsewu • BAPPERIDA',
        title: 'Merencanakan Pembangunan,',
        highlight: 'Menggerakkan Riset & Inovasi',
        description:
            'Portal resmi Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu. Akses dokumen kebijakan daerah (RPJMD/RKPD), riset tematik, publikasi 6 bidang, dan pantau indeks capaian daerah.',
        landmark: 'Tugu Selamat Datang Pringsewu',
        landmarkSubtitle: 'Gerbang Ikonik Bambu Bermahkota Siger Emas Lampung',
        landmarkBadge: 'Ikon Selamat Datang',
        image: '/images/hero/hero_welcome_arch.jpg',
        primaryCta: { label: 'Unduh Dokumen RKPD', href: '/dokumen' },
        secondaryCta: { label: 'Layanan & Aspirasi', href: '/layanan' },
        quickStat: { label: 'Indeks Inovasi Daerah', value: '62.45', desc: 'Sangat Inovatif' },
    },
    {
        id: 2,
        tag: 'Ketangguhan & Semangat Gotong Royong',
        title: 'Harmoni Pembangunan Tangguh,',
        highlight: 'Pringsewu Berprestasi Dunia',
        description:
            'Menumbuhkan pembangunan manusia unggul, penguatan ekonomi kerakyatan, serta ketangguhan daerah yang berdaya saing global terinspirasi kejayaan atlet angkat besi kebanggaan Pringsewu.',
        landmark: 'Tugu Gajah Angkat Besi',
        landmarkSubtitle: 'Monumen Simbol Kejayaan Atlet & Gotong Royong Pringsewu',
        landmarkBadge: 'Ikon Prestasi Daerah',
        image: '/images/hero/hero_tugu_gajah.jpg',
        primaryCta: { label: 'Lihat Indeks Capaian', href: '#indeks-section' },
        secondaryCta: { label: 'Publikasi Riset & Berita', href: '/berita' },
        quickStat: { label: 'Daya Saing Daerah', value: '3.42', desc: 'Kategori Tinggi' },
    },
    {
        id: 3,
        tag: 'Infrastruktur Strategis & Lingkungan Lestari',
        title: 'Pengelolaan Ruang & Ketahanan Pangan,',
        highlight: 'Masa Depan Berkelanjutan',
        description:
            'Optimalisasi tata ruang terpadu, konservasi sumber daya air, dan kedaulatan pangan berkelanjutan melalui Bendungan Way Sekampung untuk kemakmuran generasi kini dan masa depan.',
        landmark: 'Bendungan Way Sekampung',
        landmarkSubtitle: 'Kedaulatan Irigasi Pertanian & Daya Air Kabupaten Pringsewu',
        landmarkBadge: 'Proyek Strategis Nasional',
        image: '/images/hero/hero_way_sekampung.jpg',
        primaryCta: { label: 'Kajian Perencanaan', href: '/dokumen' },
        secondaryCta: { label: 'Survei Kepuasan (IKM)', href: '/layanan' },
        quickStat: { label: 'Pengelolaan Keuangan (IPKD)', value: '84.10', desc: 'Sangat Baik' },
    },
];

const slides = computed<HeroSlide[]>(() => {
    if (props.heroSlides && props.heroSlides.length > 0) {
        return props.heroSlides.map((s, idx) => ({
            id: idx + 1,
            tag: s.tag,
            title: s.title,
            highlight: s.highlight,
            description: s.description,
            landmark: s.landmark,
            landmarkSubtitle: s.landmark_subtitle || '',
            landmarkBadge: s.landmark_badge,
            image: s.image_path,
            primaryCta: {
                label: s.primary_cta_label || 'Unduh Dokumen RKPD',
                href: s.primary_cta_href || '/dokumen',
            },
            secondaryCta: {
                label: s.secondary_cta_label || 'Layanan & Aspirasi',
                href: s.secondary_cta_href || '/layanan',
            },
            quickStat: {
                label: s.quick_stat_label || 'Indeks Inovasi Daerah',
                value: s.quick_stat_value || '62.45',
                desc: s.quick_stat_desc || 'Sangat Inovatif',
            },
        }));
    }
    return defaultSlides;
});

const currentSlideIndex = ref(0);
const isPaused = ref(false);
let timer: ReturnType<typeof setInterval> | null = null;

const currentSlide = computed(() => slides.value[currentSlideIndex.value] ?? defaultSlides[0]);

const nextSlide = () => {
    currentSlideIndex.value = (currentSlideIndex.value + 1) % slides.value.length;
};

const prevSlide = () => {
    currentSlideIndex.value = (currentSlideIndex.value - 1 + slides.value.length) % slides.value.length;
};

const setSlide = (idx: number) => {
    currentSlideIndex.value = idx;
};

const startTimer = () => {
    stopTimer();
    timer = setInterval(() => {
        if (!isPaused.value) {
            nextSlide();
        }
    }, 6500);
};

const stopTimer = () => {
    if (timer) {
        clearInterval(timer);
        timer = null;
    }
};

onMounted(() => {
    startTimer();
});

onUnmounted(() => {
    stopTimer();
});
</script>

<template>
    <Head title="Portal Resmi BAPPERIDA Kabupaten Pringsewu" />

    <PublicLayout>
        <!-- Full Page Hero Slider Section (Pas Layar Laptop & Desktop Tanpa Perlu Scroll) -->
        <section
            class="relative z-20 w-full h-[calc(100vh-100px)] min-h-[500px] max-h-[680px] lg:max-h-[720px] flex items-center bg-slate-950 text-white select-none border-b border-slate-800"
            @mouseenter="isPaused = true"
            @mouseleave="isPaused = false"
        >
            <!-- Background Slider Images (Prompt Crossfade + Smooth Ken Burns) -->
            <div class="absolute inset-0 w-full h-full overflow-hidden">
                <div
                    v-for="(slide, index) in slides"
                    :key="slide.id"
                    class="absolute inset-0 w-full h-full transition-opacity duration-500 ease-out"
                    :class="index === currentSlideIndex ? 'opacity-100 z-10' : 'opacity-0 z-0 pointer-events-none'"
                >
                    <img
                        :src="slide.image"
                        :alt="slide.landmark"
                        class="w-full h-full object-cover object-center transition-transform duration-6000 ease-out"
                        :class="index === currentSlideIndex ? 'scale-105' : 'scale-100'"
                        loading="eager"
                    />
                </div>
            </div>

            <!-- Left Contrast Overlay (Teks terbaca tajam & jelas) -->
            <div class="absolute inset-0 bg-linear-to-r from-slate-950/95 via-slate-950/80 to-transparent z-10 pointer-events-none" />

            <!-- Right Semitransparent Overlay (Overlay terlihat sedikit jelas di sebelah kanan) -->
            <div class="absolute top-0 right-0 bottom-0 w-full md:w-7/12 lg:w-1/2 bg-linear-to-l from-slate-950/80 via-slate-950/35 to-transparent z-10 pointer-events-none" />

            <!-- Top & Bottom Soft Gradient Fades -->
            <div class="absolute inset-x-0 top-0 h-24 bg-linear-to-b from-slate-950/70 to-transparent z-10 pointer-events-none" />
            <div class="absolute inset-x-0 bottom-0 h-24 bg-linear-to-t from-slate-950 via-slate-950/50 to-transparent z-10 pointer-events-none" />

            <!-- Slider Content Container -->
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-6 sm:py-8 lg:py-10 relative z-20 w-full">
                <div class="max-w-3xl space-y-4 sm:space-y-5">
                    <!-- Main Heading & Deskripsi dengan Animasi Smooth dari Kiri ke Kanan -->
                    <div class="min-h-[110px] sm:min-h-[125px] flex flex-col justify-center overflow-hidden">
                        <Transition name="hero-slide" mode="out-in">
                            <div :key="currentSlide.id" class="space-y-2.5 sm:space-y-3">
                                <h1 class="text-2xl sm:text-3xl lg:text-[36px] xl:text-[42px] font-black text-white tracking-tight leading-[1.16]">
                                    {{ currentSlide.title }}
                                    <span class="block text-teal-400 bg-linear-to-r from-teal-300 via-emerald-300 to-amber-300 bg-clip-text text-transparent">
                                        {{ currentSlide.highlight }}
                                    </span>
                                </h1>

                                <p class="text-xs sm:text-sm text-slate-200/90 leading-relaxed max-w-2xl font-normal drop-shadow-sm line-clamp-2 sm:line-clamp-3">
                                    {{ currentSlide.description }}
                                </p>
                            </div>
                        </Transition>
                    </div>

                    <!-- Integrated Global Search Bar with Google-Style Live Preview -->
                    <div ref="searchContainerRef" class="relative max-w-xl z-40">
                        <form @submit.prevent="handleHeroSearch">
                            <div class="relative flex items-center bg-slate-900/65 hover:bg-slate-900/85 focus-within:bg-slate-900 border-2 border-white/25 hover:border-teal-400/80 focus-within:border-teal-400 rounded-2xl p-1 sm:p-1.5 transition-all shadow-xl backdrop-blur-md">
                                <Search class="w-4 h-4 sm:w-5 sm:h-5 text-teal-400 ml-3 shrink-0" />
                                <input
                                    v-model="heroSearchQuery"
                                    type="text"
                                    autocomplete="off"
                                    placeholder="Cari dokumen RKPD, berita, agenda, layanan, atau topik riset..."
                                    class="w-full bg-transparent px-2.5 py-1.5 text-xs sm:text-sm text-white placeholder-slate-300 outline-none"
                                    @focus="isLiveDropdownOpen = heroSearchQuery.trim().length >= 2"
                                    @keydown="handleHeroSearchKeydown"
                                />
                                <button
                                    v-if="heroSearchQuery"
                                    type="button"
                                    aria-label="Hapus pencarian"
                                    class="p-1.5 text-slate-300 hover:text-white transition-colors cursor-pointer shrink-0"
                                    @click="heroSearchQuery = ''; isLiveDropdownOpen = false"
                                >
                                    <X class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="submit"
                                    class="px-4 py-2 rounded-xl text-xs font-bold text-white bg-teal-600 hover:bg-teal-500 active:scale-[0.98] transition-all shrink-0 cursor-pointer shadow-md flex items-center gap-1.5"
                                >
                                    <span>Cari Data</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </form>

                        <!-- Google-Style Live Search Dropdown Preview -->
                        <Transition
                            enter-active-class="transition ease-out duration-150"
                            enter-from-class="opacity-0 -translate-y-1.5 scale-[0.99]"
                            enter-to-class="opacity-100 translate-y-0 scale-100"
                            leave-active-class="transition ease-in duration-100"
                            leave-from-class="opacity-100 translate-y-0"
                            leave-to-class="opacity-0 -translate-y-1"
                        >
                            <div
                                v-if="isLiveDropdownOpen && heroSearchQuery.trim().length >= 2"
                                class="absolute left-0 right-0 top-full mt-2 bg-white/98 backdrop-blur-xl rounded-xl border border-slate-200/90 shadow-2xl overflow-hidden text-left z-50"
                            >
                                <div v-if="isSearchingLive" class="px-4 py-5 flex items-center justify-center gap-2 text-xs text-slate-500">
                                    <Loader2 class="w-4 h-4 animate-spin text-[#006c3a]" />
                                    <span>Mencari di seluruh portal BAPPERIDA...</span>
                                </div>

                                <template v-else-if="liveResults.length > 0">
                                    <div
                                        class="max-h-[340px] overflow-y-auto divide-y divide-slate-100"
                                        @mouseleave="highlightedIdx = -1"
                                    >
                                        <Link
                                            v-for="(item, idx) in liveResults"
                                            :key="`${item.url}-${idx}`"
                                            :href="item.url"
                                            :class="[
                                                highlightedIdx === idx ? 'bg-emerald-50/90' : 'hover:bg-slate-50',
                                                'block px-4 py-2.5 transition-colors',
                                            ]"
                                            @mouseenter="highlightedIdx = idx"
                                            @click="isLiveDropdownOpen = false"
                                        >
                                            <div class="flex items-center justify-between gap-2 mb-0.5">
                                                <span class="text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a] bg-emerald-50 border border-emerald-200/70 px-1.5 py-0.5 rounded-xs">
                                                    {{ item.category }}
                                                </span>
                                                <span class="text-[10px] font-mono text-slate-400 truncate">
                                                    {{ item.url }}
                                                </span>
                                            </div>
                                            <div
                                                class="text-xs sm:text-[13px] font-bold text-slate-900 leading-snug line-clamp-1"
                                                v-html="highlightLiveText(item.title)"
                                            />
                                            <p
                                                v-if="item.snippet"
                                                class="text-[11px] text-slate-500 line-clamp-1 mt-0.5"
                                                v-html="highlightLiveText(item.snippet)"
                                            />
                                        </Link>
                                    </div>

                                    <button
                                        type="button"
                                        class="w-full px-4 py-2.5 bg-slate-50 hover:bg-emerald-50 border-t border-slate-200/80 text-xs font-bold text-[#024425] flex items-center justify-between transition-colors cursor-pointer"
                                        @mouseenter="highlightedIdx = -1"
                                        @click="goToFullSearch"
                                    >
                                        <span>
                                            Lihat semua {{ liveTotal }} hasil untuk "{{ heroSearchQuery.trim() }}"
                                        </span>
                                        <ArrowRight class="w-3.5 h-3.5 text-[#006c3a]" />
                                    </button>
                                </template>

                                <div v-else class="px-4 py-5 text-center space-y-1">
                                    <p class="text-xs font-bold text-slate-700">
                                        Tidak ditemukan hasil cepat untuk "{{ heroSearchQuery.trim() }}"
                                    </p>
                                    <p class="text-[11px] text-slate-500">
                                        Coba kata kunci lain seperti RKPD, Stunting, LAKIP, Berita, atau PPID.
                                    </p>
                                </div>
                            </div>
                        </Transition>
                    </div>

                    <!-- Action Buttons -->
                    <div class="flex flex-wrap items-center gap-3 pt-0.5">
                        <Link
                            :href="currentSlide.primaryCta.href"
                            class="inline-flex items-center gap-2 px-4 sm:px-5 py-2 sm:py-2.5 rounded-xl text-xs sm:text-sm font-bold text-white bg-teal-600 hover:bg-teal-500 active:scale-95 transition-all shadow-lg cursor-pointer"
                        >
                            <span>{{ currentSlide.primaryCta.label }}</span>
                            <ArrowRight class="w-4 h-4" />
                        </Link>
                        <Link
                            :href="currentSlide.secondaryCta.href"
                            class="inline-flex items-center gap-2 px-4 sm:px-5 py-2 sm:py-2.5 rounded-xl text-xs sm:text-sm font-bold text-slate-200 bg-white/10 hover:bg-white/20 border border-white/20 backdrop-blur-md active:scale-95 transition-all cursor-pointer"
                        >
                            <span>{{ currentSlide.secondaryCta.label }}</span>
                        </Link>
                    </div>
                </div>
            </div>

            <!-- Compact Corner Widget: Landmark Info & Controls (Pojok Kanan Bawah) -->
            <div class="absolute bottom-4 right-4 sm:bottom-6 sm:right-8 z-30 flex items-center gap-2.5 sm:gap-3 bg-slate-950/75 hover:bg-slate-950/90 backdrop-blur-xl border border-white/20 px-3.5 py-2 sm:px-4 sm:py-2.5 rounded-2xl shadow-2xl transition-all">
                <!-- Landmark Info (Compact) -->
                <div class="flex items-center gap-2.5 pr-3 border-r border-white/15 max-w-[200px] sm:max-w-xs">
                    <MapPin class="w-4 h-4 text-teal-300 shrink-0" />
                    <span class="w-px h-7 bg-white/15 shrink-0" aria-hidden="true" />
                    <div class="truncate">
                        <Transition name="corner-slide" mode="out-in">
                            <div :key="currentSlide.id" class="truncate">
                                <span class="text-[10px] font-bold text-teal-400 uppercase tracking-wider block leading-none">
                                    {{ currentSlide.landmarkBadge }} • {{ currentSlideIndex + 1 }}/{{ slides.length }}
                                </span>
                                <span class="text-xs sm:text-sm font-bold text-white leading-tight block mt-1 truncate">
                                    {{ currentSlide.landmark }}
                                </span>
                            </div>
                        </Transition>
                    </div>
                </div>

                <!-- Navigation Buttons -->
                <div class="flex items-center gap-1.5">
                    <button
                        type="button"
                        @click="prevSlide"
                        aria-label="Slide Sebelumnya"
                        class="w-8 h-8 rounded-xl bg-white/10 hover:bg-teal-600 text-white flex items-center justify-center transition-all active:scale-90 cursor-pointer"
                    >
                        <ChevronLeft class="w-4 h-4" />
                    </button>
                    <button
                        type="button"
                        @click="nextSlide"
                        aria-label="Slide Berikutnya"
                        class="w-8 h-8 rounded-xl bg-white/10 hover:bg-teal-600 text-white flex items-center justify-center transition-all active:scale-90 cursor-pointer"
                    >
                        <ChevronRight class="w-4 h-4" />
                    </button>
                </div>

                <!-- Slide Indicators -->
                <div class="hidden sm:flex items-center gap-1.5 pl-1">
                    <button
                        v-for="(s, idx) in slides"
                        :key="s.id"
                        type="button"
                        @click="setSlide(idx)"
                        :aria-label="'Pilih Slide ' + (idx + 1)"
                        class="h-1.5 rounded-full transition-all duration-300 cursor-pointer"
                        :class="idx === currentSlideIndex ? 'w-5 bg-teal-400' : 'w-1.5 bg-white/30 hover:bg-white/60'"
                    />
                </div>
            </div>
        </section>

        <!-- Menu Shortcut Layanan & Aplikasi Strategis (16 Ikon Dinamis) -->
        <section
            v-if="props.shortcuts && props.shortcuts.length > 0"
            class="py-10 sm:py-12 bg-[#F8FAFC] border-b border-slate-200/70"
            aria-label="Menu Shortcut BAPPERIDA Kabupaten Pringsewu"
        >
            <div class="max-w-7xl mx-auto px-4 sm:px-8">
                <div class="grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-8 gap-3 sm:gap-3.5">
                    <template v-for="item in props.shortcuts" :key="item.id">
                        <a
                            v-if="item.open_in_new_tab || item.link_url.startsWith('http://') || item.link_url.startsWith('https://')"
                            :href="item.link_url"
                            :target="item.open_in_new_tab ? '_blank' : undefined"
                            :rel="item.open_in_new_tab ? 'noopener noreferrer' : undefined"
                            :title="item.subtitle || item.title"
                            class="group bg-white rounded-md border border-slate-200/85 hover:border-[#006c3a]/55 px-3 py-4 flex flex-col items-center justify-start text-center gap-2.5 shadow-2xs hover:shadow-md hover:-translate-y-0.5 transition-all duration-200"
                        >
                            <div class="w-14 h-14 flex items-center justify-center shrink-0 group-hover:scale-105 transition-transform duration-200">
                                <img
                                    :src="item.icon_path"
                                    :alt="item.title"
                                    loading="lazy"
                                    class="w-full h-full object-contain"
                                />
                            </div>
                            <span class="text-[11px] sm:text-xs font-bold text-[#024425] group-hover:text-[#006c3a] leading-snug line-clamp-2 transition-colors">
                                {{ item.title }}
                            </span>
                        </a>

                        <Link
                            v-else
                            :href="item.link_url"
                            :title="item.subtitle || item.title"
                            class="group bg-white rounded-md border border-slate-200/85 hover:border-[#006c3a]/55 px-3 py-4 flex flex-col items-center justify-start text-center gap-2.5 shadow-2xs hover:shadow-md hover:-translate-y-0.5 transition-all duration-200"
                        >
                            <div class="w-14 h-14 flex items-center justify-center shrink-0 group-hover:scale-105 transition-transform duration-200">
                                <img
                                    :src="item.icon_path"
                                    :alt="item.title"
                                    loading="lazy"
                                    class="w-full h-full object-contain"
                                />
                            </div>
                            <span class="text-[11px] sm:text-xs font-bold text-[#024425] group-hover:text-[#006c3a] leading-snug line-clamp-2 transition-colors">
                                {{ item.title }}
                            </span>
                        </Link>
                    </template>
                </div>
            </div>
        </section>

        <!-- Warta & Publikasi 6 Bidang (Clean White + Motif Tapis Transparan Tipis) -->
        <section class="relative overflow-hidden bg-white border-b border-slate-200/80 pt-16 pb-20 sm:pt-20 sm:pb-24">
            <!-- Background Tapis Transparan Tipis -->
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-[0.06] pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div
                class="absolute inset-0 bg-gradient-to-b from-white/90 via-white/60 to-white/85 pointer-events-none"
                aria-hidden="true"
            />

            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-8">
                <!-- Editorial Header -->
                <div class="flex flex-col md:flex-row md:items-end justify-between gap-4 border-b border-slate-300/70 pb-5">
                    <div class="space-y-1.5">
                        <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                            <span class="w-5 h-[2px] bg-[#006c3a]" aria-hidden="true" />
                            <span>Kilas Informasi Publik</span>
                        </span>
                        <h2 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight">
                            Warta & Publikasi 6 Bidang
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600 max-w-2xl leading-relaxed">
                            Liputan kegiatan perencanaan pembangunan, evaluasi kinerja, riset terpadu, dan inovasi daerah Kabupaten Pringsewu.
                        </p>
                    </div>

                    <Link
                        href="/berita"
                        class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors shadow-xs self-start md:self-auto shrink-0"
                    >
                        <span>Arsip Seluruh Berita</span>
                        <ArrowRight class="w-3.5 h-3.5" />
                    </Link>
                </div>

                <!-- 6 Bidang Filter Bar (Sharp, Editorial, Anti-AI Slop) -->
                <div class="flex items-center gap-1.5 overflow-x-auto pb-1 text-xs">
                    <button
                        type="button"
                        :class="[
                            activeBidang === 'semua'
                                ? 'bg-[#024425] text-white border-[#024425]'
                                : 'bg-white/90 text-slate-700 border-slate-300/80 hover:border-[#006c3a] hover:text-[#024425]',
                            'px-3.5 py-2 rounded-sm border font-bold transition-all whitespace-nowrap cursor-pointer inline-flex items-center gap-1.5',
                        ]"
                        @click="activeBidang = 'semua'"
                    >
                        <span>Semua Bidang</span>
                        <span
                            :class="[
                                activeBidang === 'semua' ? 'bg-white/15 text-emerald-200' : 'bg-slate-100 text-slate-500',
                                'text-[10px] px-1.5 py-0.5 rounded-xs font-extrabold tabular-nums',
                            ]"
                        >
                            {{ (props.latestNews ?? []).length }}
                        </span>
                    </button>

                    <Link
                        v-for="cat in (props.categories ?? [])"
                        :key="cat.id"
                        :href="`/berita/${cat.slug}`"
                        class="bg-white/90 text-slate-700 border-slate-300/80 hover:bg-[#024425] hover:text-white hover:border-[#024425] px-3.5 py-2 rounded-sm border font-semibold transition-all whitespace-nowrap inline-flex items-center gap-1.5 group/bidang"
                    >
                        <span class="text-[#006c3a] group-hover/bidang:text-emerald-300 font-extrabold transition-colors">
                            {{ cat.code }}
                        </span>
                        <span class="opacity-40">•</span>
                        <span>{{ cat.name }}</span>
                    </Link>
                </div>

                <!-- Modern Asymmetric Editorial Magazine Grid -->
                <div v-if="filteredNews.length > 0" class="space-y-6">
                    <!-- Top Row: Lead Story (7 cols) + Editorial Stack (5 cols) -->
                    <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-stretch">
                        <!-- Lead Story -->
                        <article
                            v-if="leadNews"
                            class="lg:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden flex flex-col group"
                        >
                            <div class="relative aspect-[16/10] bg-slate-900 overflow-hidden">
                                <img
                                    :src="leadNews.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                    :alt="leadNews.title"
                                    class="w-full h-full object-cover group-hover:scale-[1.03] transition-transform duration-700 ease-out"
                                />
                                <div class="absolute inset-0 bg-gradient-to-t from-slate-950/75 via-slate-950/15 to-transparent" />

                                <div class="absolute top-4 left-4 flex items-center gap-2">
                                    <Link
                                        :href="`/berita/${leadNews.category_slug}`"
                                        class="px-2.5 py-1 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-extrabold uppercase tracking-wider transition-colors"
                                    >
                                        {{ leadNews.category_code }}
                                    </Link>
                                    <Link
                                        :href="`/berita/${leadNews.category_slug}`"
                                        class="px-2.5 py-1 rounded-xs bg-white/95 hover:bg-emerald-50 text-[#024425] text-[11px] font-bold transition-colors"
                                    >
                                        {{ leadNews.category_name }}
                                    </Link>
                                </div>

                                <div class="absolute bottom-3.5 left-4 right-4 flex items-center justify-between text-[11px] font-medium text-white/90">
                                    <span class="inline-flex items-center gap-1.5">
                                        <Calendar class="w-3.5 h-3.5 text-emerald-300" />
                                        {{ formatNewsDate(leadNews.published_at) }}
                                    </span>
                                    <span class="inline-flex items-center gap-1.5">
                                        <Eye class="w-3.5 h-3.5 text-emerald-300" />
                                        {{ leadNews.views_count }} dibaca
                                    </span>
                                </div>
                            </div>

                            <div class="p-6 flex-1 flex flex-col justify-between gap-4">
                                <div class="space-y-2.5">
                                    <h3 class="text-xl sm:text-2xl font-extrabold text-slate-900 leading-snug group-hover:text-[#024425] transition-colors">
                                        <Link :href="`/berita/${leadNews.slug}`">
                                            {{ leadNews.title }}
                                        </Link>
                                    </h3>
                                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed line-clamp-3">
                                        {{ leadNews.excerpt }}
                                    </p>
                                </div>

                                <div class="pt-4 border-t border-slate-100 flex items-center justify-between">
                                    <span class="text-xs font-medium text-slate-400">
                                        Sorotan Utama BAPPERIDA
                                    </span>
                                    <Link
                                        :href="`/berita/${leadNews.slug}`"
                                        class="inline-flex items-center gap-1.5 text-xs font-bold text-[#024425] hover:text-[#006c3a] group/read"
                                    >
                                        <span>Baca Selengkapnya</span>
                                        <ArrowRight class="w-3.5 h-3.5 group-hover/read:translate-x-0.5 transition-transform" />
                                    </Link>
                                </div>
                            </div>
                        </article>

                        <!-- Right Editorial Stack (4 Stories) -->
                        <div class="lg:col-span-5 bg-white/95 backdrop-blur-xs rounded-md border border-slate-200/90 shadow-sm divide-y divide-slate-100 flex flex-col justify-between">
                            <div class="px-5 py-3.5 border-b border-slate-100 flex items-center justify-between">
                                <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                    Warta Pilihan Bidang
                                </span>
                                <span class="text-[11px] font-semibold text-slate-400">
                                    Terbaru
                                </span>
                            </div>

                            <div class="divide-y divide-slate-100 flex-1">
                                <article
                                    v-for="art in stackNews"
                                    :key="art.id"
                                    class="p-4 flex gap-3.5 hover:bg-emerald-50/40 transition-colors group"
                                >
                                    <div class="w-24 h-18 rounded-sm overflow-hidden bg-slate-100 shrink-0">
                                        <img
                                            :src="art.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                            :alt="art.title"
                                            loading="lazy"
                                            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
                                        />
                                    </div>
                                    <div class="min-w-0 flex-1 flex flex-col justify-between">
                                        <div class="space-y-1">
                                            <div class="flex items-center gap-2 text-[10px]">
                                                <Link
                                                    :href="`/berita/${art.category_slug}`"
                                                    class="font-extrabold text-[#006c3a] hover:underline uppercase"
                                                >
                                                    {{ art.category_code }}
                                                </Link>
                                                <span class="text-slate-300">•</span>
                                                <span class="text-slate-400">
                                                    {{ formatNewsDate(art.published_at) }}
                                                </span>
                                            </div>
                                            <h4 class="text-xs sm:text-[13px] font-bold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                                <Link :href="`/berita/${art.slug}`">
                                                    {{ art.title }}
                                                </Link>
                                            </h4>
                                        </div>
                                        <span class="text-[10px] text-slate-400 inline-flex items-center gap-1 mt-1">
                                            <Eye class="w-3 h-3" /> {{ art.views_count }} dibaca
                                        </span>
                                    </div>
                                </article>
                            </div>
                        </div>
                    </div>

                    <!-- Bottom Row: Compact Editorial Strip (up to 5 more stories) -->
                    <div v-if="moreNews.length > 0" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-4">
                        <article
                            v-for="art in moreNews"
                            :key="art.id"
                            class="bg-white/95 backdrop-blur-xs rounded-md border border-slate-200/90 hover:border-[#006c3a]/50 shadow-sm overflow-hidden flex flex-col group transition-all hover:-translate-y-0.5"
                        >
                            <div class="relative aspect-[16/10] bg-slate-100 overflow-hidden">
                                <img
                                    :src="art.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                    :alt="art.title"
                                    loading="lazy"
                                    class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                                />
                                <span class="absolute top-2 left-2 px-2 py-0.5 rounded-xs bg-[#024425]/95 text-white text-[10px] font-extrabold">
                                    {{ art.category_code }}
                                </span>
                            </div>

                            <div class="p-3.5 flex-1 flex flex-col justify-between gap-2.5">
                                <div class="space-y-1">
                                    <span class="block text-[10px] text-slate-400">
                                        {{ formatNewsDate(art.published_at) }}
                                    </span>
                                    <h5 class="text-xs font-bold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                        <Link :href="`/berita/${art.slug}`">
                                            {{ art.title }}
                                        </Link>
                                    </h5>
                                </div>

                                <Link
                                    :href="`/berita/${art.slug}`"
                                    class="inline-flex items-center gap-1 text-[11px] font-bold text-[#006c3a] hover:text-[#024425]"
                                >
                                    <span>Selengkapnya</span>
                                    <ArrowRight class="w-3 h-3" />
                                </Link>
                            </div>
                        </article>
                    </div>
                </div>

                <!-- Empty State -->
                <div v-else class="text-center py-12 bg-white/95 rounded-md border border-slate-200 p-8 space-y-3">
                    <Newspaper class="w-10 h-10 text-slate-300 mx-auto" />
                    <h3 class="text-sm font-bold text-slate-700">Belum Ada Warta untuk Bidang Ini</h3>
                    <button
                        type="button"
                        class="px-4 py-2 rounded-sm text-xs font-bold bg-[#024425] text-white cursor-pointer"
                        @click="activeBidang = 'semua'"
                    >
                        Lihat Semua Bidang
                    </button>
                </div>
            </div>
        </section>

        <!-- Grafik & Peta Statistik Pembangunan Daerah (Dinamis via CMS /admin/beranda/statistik) -->
        <HomeStatsShowcase
            :config="props.homeStatsConfig"
            :development-trends="props.developmentTrends"
            :poverty-trends="props.povertyTrends"
            :stunting-trends="props.stuntingTrends"
            :gis-districts="props.gisDistricts"
        />

        <!-- Agenda Terkini (5 Agenda Sedang Berjalan & Akan Datang) -->
        <section class="py-16 bg-[#F8FAFC] border-b border-slate-200/80" aria-label="Agenda Terkini BAPPERIDA Kabupaten Pringsewu">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-8">
                <div class="flex flex-col md:flex-row md:items-end justify-between gap-4 border-b border-slate-200 pb-5">
                    <div class="space-y-1.5">
                        <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                            <span class="w-5 h-[2px] bg-[#006c3a]" aria-hidden="true" />
                            <span>Jadwal & Kegiatan Resmi</span>
                        </span>
                        <h2 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight">
                            Agenda Terkini BAPPERIDA
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600 max-w-2xl leading-relaxed">
                            Lima agenda kegiatan yang sedang berlangsung dan akan datang di lingkungan BAPPERIDA Kabupaten Pringsewu.
                        </p>
                    </div>

                    <Link
                        href="/agenda"
                        class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors shadow-xs self-start md:self-auto shrink-0"
                    >
                        <Calendar class="w-3.5 h-3.5" />
                        <span>Lihat Timeline & Semua Agenda</span>
                        <ArrowRight class="w-3.5 h-3.5" />
                    </Link>
                </div>

                <!-- 5 Active Agendas Soft Timeline List -->
                <div v-if="(props.upcomingAgendas ?? []).length > 0" class="relative space-y-3.5">
                    <div
                        class="hidden sm:block absolute left-[46px] top-6 bottom-6 w-[2px] bg-gradient-to-b from-[#006c3a]/40 via-slate-200 to-slate-200 pointer-events-none"
                        aria-hidden="true"
                    />

                    <article
                        v-for="ag in (props.upcomingAgendas ?? []).slice(0, 5)"
                        :key="ag.id"
                        class="relative bg-white rounded-md border border-slate-200/85 hover:border-[#006c3a]/45 shadow-2xs hover:shadow-md transition-all duration-200 p-4 sm:p-5 flex flex-col sm:flex-row sm:items-center gap-4 sm:gap-6 group"
                    >
                        <!-- Soft Calendar Date Block -->
                        <div class="flex sm:flex-col items-center justify-center gap-2 sm:gap-0.5 sm:w-[76px] sm:h-[76px] rounded-md bg-[#F8FAFC] border border-slate-200/90 group-hover:border-[#006c3a]/40 group-hover:bg-emerald-50/40 px-3 py-2 sm:p-2 shrink-0 text-center transition-colors z-10">
                            <span class="text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                {{ formatAgendaParts(ag.start_at, ag.end_at).month }}
                            </span>
                            <span class="text-xl sm:text-2xl font-extrabold text-[#024425] leading-none tabular-nums">
                                {{ formatAgendaParts(ag.start_at, ag.end_at).day }}
                            </span>
                            <span class="text-[10px] font-semibold text-slate-400 tabular-nums">
                                {{ formatAgendaParts(ag.start_at, ag.end_at).year }}
                            </span>
                        </div>

                        <!-- Agenda Info -->
                        <div class="min-w-0 flex-1 space-y-1.5">
                            <div class="flex flex-wrap items-center gap-2">
                                <span
                                    v-if="ag.status === 'ongoing'"
                                    class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[10px] font-extrabold uppercase tracking-wide"
                                >
                                    <span class="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse" />
                                    <span>Sedang Berjalan</span>
                                </span>
                                <span
                                    v-else
                                    class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-xs bg-slate-100 text-slate-700 border border-slate-200 text-[10px] font-bold uppercase tracking-wide"
                                >
                                    <span>Akan Datang</span>
                                </span>

                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold uppercase tracking-wider">
                                    {{ ag.category }}
                                </span>

                                <span class="inline-flex items-center gap-1 text-[11px] font-medium text-slate-500">
                                    <Clock class="w-3 h-3 text-[#006c3a]" />
                                    {{ formatAgendaParts(ag.start_at, ag.end_at).timeRange }}
                                </span>
                            </div>

                            <h3 class="text-sm sm:text-base font-extrabold text-slate-900 group-hover:text-[#024425] leading-snug transition-colors">
                                <Link :href="`/agenda/${ag.slug}`">
                                    {{ ag.title }}
                                </Link>
                            </h3>

                            <p class="text-xs text-slate-600 line-clamp-1">
                                {{ ag.summary }}
                            </p>

                            <div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px] text-slate-500 pt-0.5">
                                <span class="inline-flex items-center gap-1.5">
                                    <MapPin class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                    <span class="line-clamp-1">{{ ag.location }}</span>
                                </span>
                                <span class="inline-flex items-center gap-1.5">
                                    <Building2 class="w-3.5 h-3.5 text-slate-400 shrink-0" />
                                    <span class="line-clamp-1">{{ ag.organizer }}</span>
                                </span>
                            </div>
                        </div>

                        <!-- Action CTA -->
                        <div class="shrink-0 self-start sm:self-center">
                            <Link
                                :href="`/agenda/${ag.slug}`"
                                class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm border border-slate-200 bg-slate-50 group-hover:bg-[#024425] group-hover:border-[#024425] group-hover:text-white text-xs font-bold text-[#024425] transition-colors"
                            >
                                <span>Detail Agenda</span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                        </div>
                    </article>
                </div>

                <div v-else class="bg-white rounded-md border border-slate-200 p-10 text-center space-y-2">
                    <Calendar class="w-8 h-8 text-slate-300 mx-auto" />
                    <p class="text-xs font-semibold text-slate-500">
                        Belum ada agenda mendatang yang terjadwal saat ini.
                    </p>
                    <Link href="/agenda" class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:underline">
                        <span>Lihat Arsip Timeline Agenda</span>
                        <ArrowRight class="w-3.5 h-3.5" />
                    </Link>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>

<style scoped>
/* Transisi teks hero dari kiri ke kanan dengan kurva akselerasi halus */
.hero-slide-enter-active {
    transition: transform 0.55s cubic-bezier(0.16, 1, 0.3, 1), opacity 0.45s ease-out;
}
.hero-slide-leave-active {
    transition: transform 0.25s ease-in, opacity 0.2s ease-in;
}
.hero-slide-enter-from {
    opacity: 0;
    transform: translateX(-45px);
}
.hero-slide-leave-to {
    opacity: 0;
    transform: translateX(35px);
}

/* Transisi teks keterangan landmark pojok */
.corner-slide-enter-active {
    transition: transform 0.45s cubic-bezier(0.16, 1, 0.3, 1), opacity 0.35s ease-out;
}
.corner-slide-leave-active {
    transition: opacity 0.2s ease-in;
}
.corner-slide-enter-from {
    opacity: 0;
    transform: translateX(-20px);
}
.corner-slide-leave-to {
    opacity: 0;
}
</style>

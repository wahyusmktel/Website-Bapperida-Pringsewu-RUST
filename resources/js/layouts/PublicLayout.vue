<script setup lang="ts">
import { computed, ref, watch, onMounted, onUnmounted } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import {
    Menu,
    X,
    Home,
    FileText,
    Newspaper,
    Inbox,
    Phone,
    FileSearch,
    Shield,
    ExternalLink,
    ChevronRight,
    ChevronDown,
    ArrowUpRight,
    Search,
    Building2,
    Compass,
    Network,
    FileCheck,
    Users,
    BarChart3,
    PhoneCall,
    BookOpen,
    Lightbulb,
    TrendingUp,
    Layers,
    Activity,
    Award as AwardIcon,
    Calendar,
    Megaphone,
    Globe,
    ClipboardCheck,
    Download,
    MapPin,
    Mail,
    Instagram,
    Youtube,
    LogIn,
} from 'lucide-vue-next';
import { notify } from '@/lib/toast';
import { activeLang, initLanguage, setLanguage } from '@/lib/i18n';
import SiteLoader from '@/components/SiteLoader.vue';
import HeaderThemeOrnaments from '@/components/HeaderThemeOrnaments.vue';
import { getHeaderThemeStyle } from '@/lib/headerThemes';

interface Props {
    title?: string;
}

defineProps<Props>();

const page = usePage();
const isScrolled = ref(false);
const isMobileMenuOpen = ref(false);
const isProfileDropdownOpen = ref(false);
const isMobileProfileOpen = ref(false);
const isDocumentDropdownOpen = ref(false);
const isMobileDocumentOpen = ref(false);
const isNewsDropdownOpen = ref(false);
const isMobileNewsOpen = ref(false);
const isReportDropdownOpen = ref(false);
const isMobileReportOpen = ref(false);
const isServiceDropdownOpen = ref(false);
const isMobileServiceOpen = ref(false);

const syncMobileAccordions = (url: string) => {
    const cleanUrl = url || '/';
    const isRkpdShortcut =
        cleanUrl === '/dokumen/perencanaan?jenis=RKPD' ||
        cleanUrl.startsWith('/dokumen/perencanaan?jenis=RKPD&');

    isMobileProfileOpen.value = cleanUrl.startsWith('/profil');
    isMobileDocumentOpen.value = cleanUrl.startsWith('/dokumen') && !isRkpdShortcut;
    isMobileNewsOpen.value = cleanUrl.startsWith('/berita');
    isMobileReportOpen.value = cleanUrl.startsWith('/laporan');
    isMobileServiceOpen.value =
        cleanUrl.startsWith('/layanan') ||
        cleanUrl.startsWith('/audit-sppg') ||
        cleanUrl.startsWith('/pengajuan-data') ||
        isRkpdShortcut;
};

watch(
    () => page.url,
    (newUrl) => {
        syncMobileAccordions(newUrl);
    },
    { immediate: true },
);

// Live WIB date & time
const currentDateTime = ref('');
let clockTimer: ReturnType<typeof setInterval> | null = null;

const monthNamesId = [
    'Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni',
    'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember',
];
const monthNamesEn = [
    'January', 'February', 'March', 'April', 'May', 'June',
    'July', 'August', 'September', 'October', 'November', 'December',
];

const updateClock = () => {
    const now = new Date();
    const parts = new Intl.DateTimeFormat('en-GB', {
        timeZone: 'Asia/Jakarta',
        day: '2-digit',
        month: '2-digit',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
    }).formatToParts(now);

    const getPart = (type: string) => parts.find((p) => p.type === type)?.value ?? '00';
    const day = Number(getPart('day'));
    const monthIdx = Math.max(0, Math.min(11, Number(getPart('month')) - 1));
    const year = getPart('year');
    const hour = getPart('hour');
    const minute = getPart('minute');
    const second = getPart('second');

    const monthName = activeLang.value === 'en' ? monthNamesEn[monthIdx] : monthNamesId[monthIdx];
    currentDateTime.value = `${day} ${monthName} ${year} | ${hour}.${minute}.${second} WIB`;
};

const switchLang = async (lang: 'id' | 'en') => {
    if (activeLang.value === lang) return;
    notify.info(
        lang === 'id'
            ? 'Mengembalikan ke Bahasa Indonesia (ID)...'
            : 'Switching entire site to English (EN)...',
        lang === 'id'
            ? 'Seluruh halaman akan ditampilkan dalam bahasa asli.'
            : 'All page content and dynamic records are being translated.'
    );
    await setLanguage(lang);
    updateClock();
};

interface RunningTextShared {
    id: string;
    content: string;
    link_url?: string | null;
}

const dynamicRunningTexts = computed<RunningTextShared[]>(() => {
    const raw = page.props.runningTexts as RunningTextShared[] | undefined;
    if (Array.isArray(raw)) {
        return raw;
    }
    return [
        {
            id: 'fallback-1',
            content:
                'Selamat Datang di Portal Resmi BAPPERIDA Kabupaten Pringsewu — Maju, Mandiri, dan Berkelanjutan',
            link_url: null,
        },
    ];
});

interface SiteSettingsShared {
    show_topbar?: boolean;
    show_datetime?: boolean;
    show_language_switcher?: boolean;
    topbar_bg_color?: string;
    tiktok_url?: string | null;
    show_tiktok?: boolean;
    instagram_url?: string | null;
    show_instagram?: boolean;
    facebook_url?: string | null;
    show_facebook?: boolean;
    youtube_url?: string | null;
    show_youtube?: boolean;
    office_phone?: string | null;
    office_email?: string | null;
}

const siteSettings = computed<SiteSettingsShared>(() => {
    return (page.props.siteSettings as SiteSettingsShared | undefined) ?? {};
});

const showTopbar = computed(() => siteSettings.value.show_topbar ?? true);
const showTopbarDatetime = computed(() => siteSettings.value.show_datetime ?? true);
const showLanguageSwitcher = computed(() => siteSettings.value.show_language_switcher ?? true);
const topbarBgColor = computed(() => siteSettings.value.topbar_bg_color || '#024425');

const socialMediaLinks = computed(() => {
    const s = siteSettings.value;
    const links: { name: string; href: string; key: string }[] = [];

    if (s.show_tiktok ?? true) {
        const url = s.tiktok_url ?? 'https://www.tiktok.com/@bapperidapsw';
        if (url) links.push({ name: 'TikTok', href: url, key: 'tiktok' });
    }
    if (s.show_instagram ?? true) {
        const url = s.instagram_url ?? 'https://www.instagram.com/bapperidapsw';
        if (url) links.push({ name: 'Instagram', href: url, key: 'instagram' });
    }
    if (s.show_facebook ?? true) {
        const url = s.facebook_url ?? 'https://www.facebook.com/';
        if (url) links.push({ name: 'Facebook', href: url, key: 'facebook' });
    }
    if (s.show_youtube ?? true) {
        const url = s.youtube_url ?? 'https://www.youtube.com/@swarabapperida';
        if (url) links.push({ name: 'YouTube', href: url, key: 'youtube' });
    }

    return links;
});

const handleScroll = () => {
    isScrolled.value = window.scrollY > 20;
};

onMounted(() => {
    initLanguage();
    updateClock();
    clockTimer = setInterval(updateClock, 1000);
    window.addEventListener('scroll', handleScroll);
});

onUnmounted(() => {
    if (clockTimer) {
        clearInterval(clockTimer);
    }
    window.removeEventListener('scroll', handleScroll);
});

const profileSubMenus = [
    { name: 'Profil Bapperida', href: '/profil/bapperida', desc: 'Sejarah pembentukan, regulasi, & ruang lingkup', icon: Building2 },
    { name: 'Visi dan Misi', href: '/profil/visi-misi', desc: 'Arah haluan pembangunan daerah Pringsewu', icon: Compass },
    { name: 'Struktur Organisasi', href: '/profil/struktur-organisasi', desc: 'Bagan tata kelola organisasi & 5 bidang teknis', icon: Network },
    { name: 'Tugas Pokok dan Fungsi', href: '/profil/tupoksi', desc: 'Tupoksi Bapperida sesuai Perda No. 6 Tahun 2024', icon: FileCheck },
    { name: 'Profil Pejabat', href: '/profil/pejabat', desc: 'Aparatur pimpinan perencana & pejabat eselon', icon: Users },
    { name: 'Statistik Pegawai', href: '/profil/statistik-pegawai', desc: 'Data demografi & kualifikasi ASN Bapperida', icon: BarChart3 },
    { name: 'Kontak Kami', href: '/profil/kontak', desc: 'Alamat kantor, peta, telepon, & kanal resmi', icon: PhoneCall },
];

const documentSubMenus = [
    { name: 'Dokumen Perencanaan', href: '/dokumen/perencanaan', desc: 'RPJPD, RPJMD, RKPD, Renstra & Renja daerah', icon: BookOpen },
    { name: 'Dokumen Kajian', href: '/dokumen/kajian', desc: 'Naskah akademik, riset kebijakan & kelayakan program', icon: FileSearch },
    { name: 'Dokumen Analisis', href: '/dokumen/analisis', desc: 'Analisis ekonomi makro, statistik & spasial lingkungan', icon: BarChart3 },
];

const newsSubMenus = [
    { name: 'Umum', href: '/berita/umum', desc: 'Kesekretariatan, kepegawaian, & tata usaha umum', icon: Building2 },
    { name: 'Perencanaan Pengendalian dan Evaluasi (PPE)', href: '/berita/ppe', desc: 'RPJPD, RPJMD, RKPD & evaluasi pembangunan', icon: Activity },
    { name: 'Pemerintahan dan Pembangunan Manusia (PPM)', href: '/berita/ppm', desc: 'Pendidikan, penanganan stunting & kemiskinan', icon: Users },
    { name: 'Perekonomian dan Sumber Daya Alam (PSDA)', href: '/berita/psda', desc: 'Hilirisasi pertanian, pangan & UMKM Pringsewu', icon: TrendingUp },
    { name: 'Infrastruktur dan Pengembangan Wilayah (IPW)', href: '/berita/ipw', desc: 'Tata ruang RTRW, infrastruktur & utilitas kota', icon: Layers },
    { name: 'Riset dan Inovasi Daerah (RIDA)', href: '/berita/rida', desc: 'Ekosistem riset, IID, kompetisi & inovasi daerah', icon: Lightbulb },
];

const reportSubMenus = [
    { name: 'Indeks Inovasi Daerah (IID)', href: '/laporan/iid', desc: 'Pengukuran IID & kematangan inovasi Kemendagri RI', icon: Lightbulb },
    { name: 'Indeks Daya Saing Daerah (IDSD)', href: '/laporan/idsd', desc: 'Evaluasi produktivitas & pilar daya saing BRIN', icon: TrendingUp },
    { name: 'Pengelolaan Keuangan Daerah (IPKD)', href: '/laporan/ipkd', desc: 'Transparansi fiskal & keselarasan RKPD-APBD', icon: BarChart3 },
    { name: 'LAKIP / SAKIP', href: '/laporan/lakip', desc: 'Akuntabilitas kinerja instansi pemerintah predikat A', icon: FileCheck },
];

const serviceSubMenus = [
    {
        name: 'Layanan & Aspirasi',
        href: '/layanan',
        desc: 'Kanal masukan masyarakat, pengaduan & informasi publik',
        icon: Inbox,
        badge: null,
    },
    {
        name: 'Audit SPPG (MBG)',
        href: '/audit-sppg',
        desc: 'Formulir & direktori kelayakan operasional Satgas MBG',
        icon: ClipboardCheck,
        badge: 'MBG',
    },
    {
        name: 'Unduh RKPD',
        href: '/dokumen/perencanaan?jenis=RKPD',
        desc: 'Akses cepat & unduh dokumen perencanaan tahunan',
        icon: Download,
        badge: null,
    },
    {
        name: 'Pengajuan Data',
        href: '/pengajuan-data',
        desc: 'Permohonan informasi publik',
        icon: ArrowUpRight,
        badge: null,
    },
];

const externalLinks = [
    { name: 'Pemkab Pringsewu', href: 'https://www.pringsewukab.go.id/' },
    { name: 'Satu Data Pringsewu', href: 'https://satudata.pringsewukab.go.id/' },
    { name: 'LPSE Pengadaan', href: 'https://lpse.pringsewukab.go.id/' },
    { name: 'ePajak Pringsewu', href: 'https://epajak.pringsewukab.go.id/' },
    { name: 'CCTV Pringsewu', href: 'https://cctv.pringsewukab.go.id/' },
    { name: 'SPAN LAPOR!', href: 'https://lapor.go.id/' },
];

interface FooterLinkItem {
    label: string;
    url: string;
    is_external: boolean;
}

interface FooterConfig {
    brand_title: string;
    brand_subtitle: string;
    description: string;
    address: string;
    phone: string;
    email: string;
    instagram_label: string;
    instagram_url: string;
    youtube_label: string;
    youtube_url: string;
    copyright_text: string;
    service_links: FooterLinkItem[];
    portal_links: FooterLinkItem[];
}

const footerConfig = computed<FooterConfig>(() => {
    const raw = (page.props as any)?.footerConfig;
    return {
        brand_title: raw?.brand_title || 'BAPPERIDA',
        brand_subtitle: raw?.brand_subtitle || 'Kabupaten Pringsewu',
        description:
            raw?.description ||
            'Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu bertugas merumuskan kebijakan teknis perencanaan pembangunan makro, riset terpadu, dan penguatan ekosistem inovasi daerah.',
        address:
            raw?.address ||
            'Jl. Dr. Sugiri Syarief, MPH, Komplek Perkantoran Pemkab, Kode Pos 35373, Pringsewu - Lampung',
        phone: raw?.phone ?? '0729 - 7081363',
        email: raw?.email ?? 'bapperida@pringsewukab.go.id',
        instagram_label: raw?.instagram_label ?? '@bapperidapsw',
        instagram_url: raw?.instagram_url || 'https://www.instagram.com/bapperidapsw',
        youtube_label: raw?.youtube_label ?? 'swarabapperida',
        youtube_url: raw?.youtube_url || 'https://www.youtube.com/@swarabapperida',
        copyright_text:
            raw?.copyright_text ||
            '© 2026 BAPPERIDA Kabupaten Pringsewu. Hak Cipta Dilindungi Undang-Undang.',
        service_links:
            Array.isArray(raw?.service_links) && raw.service_links.length > 0
                ? raw.service_links
                : [
                      { label: 'Dokumen Perencanaan (RKPD/RPJMD)', url: '/dokumen/perencanaan', is_external: false },
                      { label: 'Pengajuan Data & Informasi Publik', url: '/pengajuan-data', is_external: false },
                      { label: 'Survei Kepuasan Masyarakat (IKM)', url: '/ikm', is_external: false },
                      { label: 'Audit Kelayakan SPPG (MBG)', url: '/audit-sppg', is_external: false },
                      { label: 'Pengaduan SPAN-LAPOR!', url: 'https://lapor.go.id/', is_external: true },
                  ],
        portal_links:
            Array.isArray(raw?.portal_links) && raw.portal_links.length > 0
                ? raw.portal_links
                : externalLinks.slice(0, 4).map((l) => ({ label: l.name, url: l.href, is_external: true })),
    };
});

interface ResolvedHeaderThemeShared {
    theme_key?: string;
    label?: string;
    greeting?: string;
    show_ornaments?: boolean;
    source?: string;
}

const resolvedHeaderTheme = computed<ResolvedHeaderThemeShared>(() => {
    return ((page.props as any)?.headerTheme as ResolvedHeaderThemeShared | undefined) || {
        theme_key: 'default',
        label: 'Standar Resmi BAPPERIDA',
        greeting: '',
        show_ornaments: false,
        source: 'default',
    };
});

const activeHeaderThemeStyle = computed(() =>
    getHeaderThemeStyle(resolvedHeaderTheme.value.theme_key)
);

const effectiveTopbarBg = computed(() =>
    resolvedHeaderTheme.value.theme_key && resolvedHeaderTheme.value.theme_key !== 'default'
        ? activeHeaderThemeStyle.value.topbarBg
        : topbarBgColor.value
);
</script>

<template>
    <SiteLoader />
    <div class="min-h-screen bg-slate-50 text-slate-800 flex flex-col font-sans selection:bg-teal-100 selection:text-teal-900 pb-16 md:pb-0">
        <!-- Top Gov Bar (Dynamic from MariaDB + Seasonal Header Theme) -->
        <div
            v-if="showTopbar"
            class="text-emerald-50 text-xs py-2.5 sm:py-3 px-4 sm:px-8 border-b border-black/15 transition-colors"
            :style="{ backgroundColor: effectiveTopbarBg }"
        >
            <div class="max-w-7xl mx-auto flex flex-wrap items-center justify-between gap-2">
                <!-- Left: Calendar Icon + Live Date & Time WIB -->
                <div v-if="showTopbarDatetime" class="flex items-center gap-2 font-medium tracking-tight text-white">
                    <span class="inline-flex items-center justify-center w-6 h-6 rounded-sm bg-white/10 border border-white/15 text-emerald-300 shrink-0">
                        <Calendar class="w-3.5 h-3.5" />
                    </span>
                    <span class="tabular-nums text-[11px] sm:text-xs font-semibold whitespace-nowrap notranslate" translate="no">
                        {{ currentDateTime || '24 Desember 2026 | 10.55.53 WIB' }}
                    </span>
                </div>
                <div v-else />

                <!-- Right: Social Media Icons | Language Switch (ID / EN) -->
                <div class="flex items-center gap-3 sm:gap-4">
                    <!-- Social Media Icons -->
                    <div v-if="socialMediaLinks.length > 0" class="flex items-center gap-1.5 sm:gap-2">
                        <a
                            v-for="social in socialMediaLinks"
                            :key="social.key"
                            :href="social.href"
                            target="_blank"
                            rel="noopener noreferrer"
                            :title="social.name"
                            :aria-label="social.name"
                            class="inline-flex items-center justify-center w-7 h-7 rounded-sm bg-white/10 hover:bg-white/20 text-emerald-100 hover:text-white border border-white/15 hover:border-emerald-300/60 transition-all duration-150"
                        >
                            <!-- TikTok -->
                            <svg v-if="social.key === 'tiktok'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M19.59 6.69a4.83 4.83 0 0 1-3.77-4.25V2h-3.45v13.67a2.89 2.89 0 0 1-5.2 1.74 2.89 2.89 0 0 1 2.31-4.64 2.93 2.93 0 0 1 .88.13V9.4a6.84 6.84 0 0 0-1-.05A6.33 6.33 0 0 0 5 20.1a6.34 6.34 0 0 0 10.86-4.43v-7a8.16 8.16 0 0 0 4.77 1.52v-3.4a4.85 4.85 0 0 1-1-.1z"/>
                            </svg>
                            <!-- Instagram -->
                            <svg v-else-if="social.key === 'instagram'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <rect width="20" height="20" x="2" y="2" rx="5" ry="5"/>
                                <path d="M16 11.37A4 4 0 1 1 12.63 8 4 4 0 0 1 16 11.37z"/>
                                <line x1="17.5" x2="17.51" y1="6.5" y2="6.5"/>
                            </svg>
                            <!-- Facebook -->
                            <svg v-else-if="social.key === 'facebook'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M22 12c0-5.523-4.477-10-10-10S2 6.477 2 12c0 4.991 3.657 9.128 8.438 9.878v-6.987h-2.54V12h2.54V9.797c0-2.506 1.492-3.89 3.777-3.89 1.094 0 2.238.195 2.238.195v2.46h-1.26c-1.243 0-1.63.771-1.63 1.562V12h2.773l-.443 2.89h-2.33v6.988C18.343 21.128 22 16.991 22 12z"/>
                            </svg>
                            <!-- YouTube -->
                            <svg v-else-if="social.key === 'youtube'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814zM9.545 15.568V8.432L15.818 12l-6.273 3.568z"/>
                            </svg>
                        </a>
                    </div>

                    <span
                        v-if="socialMediaLinks.length > 0 && showLanguageSwitcher"
                        class="text-white/25 hidden sm:inline"
                        aria-hidden="true"
                    >|</span>

                    <!-- Language Switch (ID / EN) -->
                    <div
                        v-if="showLanguageSwitcher"
                        class="inline-flex items-center p-0.5 rounded-sm bg-black/20 border border-white/15 notranslate"
                        translate="no"
                        role="group"
                        aria-label="Language Switch"
                    >
                        <Globe class="w-3 h-3 text-emerald-300 mx-1.5 hidden sm:inline" />
                        <button
                            type="button"
                            :class="[
                                activeLang === 'id'
                                    ? 'bg-emerald-400 text-[#024425] font-extrabold shadow-2xs'
                                    : 'text-emerald-100 hover:text-white font-semibold',
                                'px-2 py-1 rounded-[3px] text-[10px] leading-none tracking-wide transition-all cursor-pointer',
                            ]"
                            @click="switchLang('id')"
                        >
                            ID
                        </button>
                        <button
                            type="button"
                            :class="[
                                activeLang === 'en'
                                    ? 'bg-emerald-400 text-[#024425] font-extrabold shadow-2xs'
                                    : 'text-emerald-100 hover:text-white font-semibold',
                                'px-2 py-1 rounded-[3px] text-[10px] leading-none tracking-wide transition-all cursor-pointer',
                            ]"
                            @click="switchLang('en')"
                        >
                            EN
                        </button>
                    </div>
                </div>
            </div>
        </div>

        <!-- Sticky Header Navigation (Mendukung Desain Hari Besar & Ornamen Halus) -->
        <header
            :class="[
                activeHeaderThemeStyle.headerBg,
                activeHeaderThemeStyle.headerBorder,
                isScrolled ? 'backdrop-blur-md shadow-xs border-b py-3' : 'border-b py-4',
                'sticky top-0 z-40 transition-all duration-200 px-4 sm:px-8 overflow-visible',
            ]"
        >
            <HeaderThemeOrnaments
                :theme-key="resolvedHeaderTheme.theme_key || 'default'"
                :show-ornaments="Boolean(resolvedHeaderTheme.show_ornaments)"
            />
            <div class="relative z-10 max-w-7xl mx-auto flex items-center justify-between">
                <!-- Logo & Identity -->
                <Link href="/" class="flex items-center gap-3 group">
                    <img
                        src="/images/logo_pringsewu.png"
                        alt="Logo Kabupaten Pringsewu"
                        class="w-9 h-11 object-contain shrink-0 group-hover:scale-105 transition-transform"
                    />
                    <div class="flex flex-col">
                        <span class="text-base font-black text-slate-900 tracking-tight leading-tight group-hover:text-teal-800 transition-colors notranslate" translate="no">
                            BAPPERIDA
                        </span>
                        <span class="text-[11px] font-semibold text-teal-800 tracking-wide uppercase notranslate" translate="no">
                            Kabupaten Pringsewu
                        </span>
                    </div>
                </Link>

                <!-- Desktop Nav Items with Hover Dropdown Sub-Menus -->
                <nav class="hidden lg:flex items-center gap-1.5">
                    <Link
                        href="/"
                        :class="[
                            page.url === '/'
                                ? 'text-teal-900 font-bold bg-teal-50/90'
                                : 'text-slate-700 hover:text-emerald-900 hover:bg-emerald-50/80 font-semibold',
                            'nav-gloss px-3.5 py-2 rounded-md text-xs transition-all duration-200',
                        ]"
                    >
                        Beranda
                    </Link>

                    <!-- Profil Menu with Hover Dropdown Sub-Menu -->
                    <div
                        class="relative"
                        @mouseenter="isProfileDropdownOpen = true"
                        @mouseleave="isProfileDropdownOpen = false"
                    >
                        <button
                            type="button"
                            :data-open="isProfileDropdownOpen"
                            @click="isProfileDropdownOpen = !isProfileDropdownOpen"
                            :class="[
                                page.url.startsWith('/profil') || isProfileDropdownOpen
                                    ? 'text-teal-900 font-bold bg-emerald-50/90'
                                    : 'text-slate-700 hover:text-emerald-900 hover:bg-emerald-50/80 font-semibold',
                                'nav-gloss px-3.5 py-2 rounded-md text-xs transition-all duration-200 flex items-center gap-1.5 cursor-pointer',
                            ]"
                        >
                            <span>Profil</span>
                            <ChevronDown
                                class="w-3.5 h-3.5 transition-transform duration-200"
                                :class="{ 'rotate-180 text-emerald-700': isProfileDropdownOpen }"
                            />
                        </button>

                        <!-- Dropdown Sub-Menu Card -->
                        <Transition
                            enter-active-class="transition duration-200 ease-out"
                            enter-from-class="opacity-0 translate-y-2 scale-95"
                            enter-to-class="opacity-100 translate-y-0 scale-100"
                            leave-active-class="transition duration-150 ease-in"
                            leave-from-class="opacity-100 translate-y-0 scale-100"
                            leave-to-class="opacity-0 translate-y-2 scale-95"
                        >
                            <div
                                v-if="isProfileDropdownOpen"
                                class="absolute left-0 top-full pt-2 z-50 w-72 sm:w-80"
                            >
                                <div class="bg-white/98 backdrop-blur-xl rounded-lg shadow-2xl border border-slate-200/90 p-2 space-y-0.5">
                                    <div class="px-3 py-1.5 border-b border-slate-100 mb-1">
                                        <span class="text-[10px] font-bold text-teal-800 uppercase tracking-wider block">
                                            Mengenal BAPPERIDA
                                        </span>
                                        <span class="text-[11px] text-slate-500">
                                            Pemerintah Kabupaten Pringsewu
                                        </span>
                                    </div>

                                    <template v-for="sub in profileSubMenus" :key="sub.name">
                                        <Link
                                            :href="sub.href"
                                            class="dropdown-item-gloss flex items-start gap-3 p-2.5 rounded-md hover:bg-emerald-50/90 transition-all duration-200 group/item"
                                            :class="{ 'bg-teal-50 text-teal-900': page.url === sub.href }"
                                            @click="isProfileDropdownOpen = false"
                                        >
                                            <div class="w-7 h-7 rounded-sm bg-teal-50 text-teal-700 group-hover/item:bg-[#065F46] group-hover/item:text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                                <component :is="sub.icon" class="w-3.5 h-3.5" />
                                            </div>
                                            <div class="space-y-0.5">
                                                <div class="text-xs font-bold text-slate-900 group-hover/item:text-[#024425] transition-colors flex items-center gap-1.5">
                                                    <span>{{ sub.name }}</span>
                                                </div>
                                                <p class="text-[10px] text-slate-500 leading-tight">
                                                    {{ sub.desc }}
                                                </p>
                                            </div>
                                        </Link>
                                    </template>
                                </div>
                            </div>
                        </Transition>
                    </div>

                    <!-- Dropdown Menu Dokumen -->
                    <div
                        class="relative"
                        @mouseenter="isDocumentDropdownOpen = true"
                        @mouseleave="isDocumentDropdownOpen = false"
                    >
                        <button
                            type="button"
                            :data-open="isDocumentDropdownOpen"
                            @click="isDocumentDropdownOpen = !isDocumentDropdownOpen"
                            :class="[
                                page.url.startsWith('/dokumen') || isDocumentDropdownOpen
                                    ? 'text-teal-900 font-bold bg-emerald-50/90'
                                    : 'text-slate-700 hover:text-emerald-900 hover:bg-emerald-50/80 font-semibold',
                                'nav-gloss px-3.5 py-2 rounded-md text-xs transition-all duration-200 flex items-center gap-1.5 cursor-pointer',
                            ]"
                        >
                            <span>Dokumen</span>
                            <ChevronDown
                                class="w-3.5 h-3.5 transition-transform duration-200"
                                :class="{ 'rotate-180 text-emerald-700': isDocumentDropdownOpen }"
                            />
                        </button>

                        <!-- Dropdown Sub-Menu Card -->
                        <Transition
                            enter-active-class="transition duration-200 ease-out"
                            enter-from-class="opacity-0 translate-y-2 scale-95"
                            enter-to-class="opacity-100 translate-y-0 scale-100"
                            leave-active-class="transition duration-150 ease-in"
                            leave-from-class="opacity-100 translate-y-0 scale-100"
                            leave-to-class="opacity-0 translate-y-2 scale-95"
                        >
                            <div
                                v-if="isDocumentDropdownOpen"
                                class="absolute left-0 top-full pt-2 z-50 w-72 sm:w-80"
                            >
                                <div class="bg-white/98 backdrop-blur-xl rounded-lg shadow-2xl border border-slate-200/90 p-2 space-y-0.5">
                                    <div class="px-3 py-1.5 border-b border-slate-100 mb-1">
                                        <span class="text-[10px] font-bold text-teal-800 uppercase tracking-wider block">
                                            Publikasi Dokumen
                                        </span>
                                        <span class="text-[11px] text-slate-500">
                                            Perencanaan, Kajian & Analisis Daerah
                                        </span>
                                    </div>

                                    <template v-for="sub in documentSubMenus" :key="sub.name">
                                        <Link
                                            :href="sub.href"
                                            class="dropdown-item-gloss flex items-start gap-3 p-2.5 rounded-md hover:bg-emerald-50/90 transition-all duration-200 group/item"
                                            :class="{ 'bg-teal-50 text-teal-900': page.url === sub.href }"
                                            @click="isDocumentDropdownOpen = false"
                                        >
                                            <div class="w-7 h-7 rounded-sm bg-teal-50 text-teal-700 group-hover/item:bg-[#065F46] group-hover/item:text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                                <component :is="sub.icon" class="w-3.5 h-3.5" />
                                            </div>
                                            <div class="space-y-0.5">
                                                <div class="text-xs font-bold text-slate-900 group-hover/item:text-[#024425] transition-colors flex items-center gap-1.5">
                                                    <span>{{ sub.name }}</span>
                                                </div>
                                                <p class="text-[10px] text-slate-500 leading-tight">
                                                    {{ sub.desc }}
                                                </p>
                                            </div>
                                        </Link>
                                    </template>
                                </div>
                            </div>
                        </Transition>
                    </div>

                    <!-- Dropdown Menu Berita 6 Bidang -->
                    <div
                        class="relative"
                        @mouseenter="isNewsDropdownOpen = true"
                        @mouseleave="isNewsDropdownOpen = false"
                    >
                        <button
                            type="button"
                            :data-open="isNewsDropdownOpen"
                            @click="isNewsDropdownOpen = !isNewsDropdownOpen"
                            :class="[
                                page.url.startsWith('/berita') || isNewsDropdownOpen
                                    ? 'text-teal-900 font-bold bg-emerald-50/90'
                                    : 'text-slate-700 hover:text-emerald-900 hover:bg-emerald-50/80 font-semibold',
                                'nav-gloss px-3.5 py-2 rounded-md text-xs transition-all duration-200 flex items-center gap-1.5 cursor-pointer',
                            ]"
                        >
                            <span>Berita</span>
                            <ChevronDown
                                class="w-3.5 h-3.5 transition-transform duration-200"
                                :class="{ 'rotate-180 text-emerald-700': isNewsDropdownOpen }"
                            />
                        </button>

                        <!-- Dropdown Sub-Menu Card -->
                        <Transition
                            enter-active-class="transition duration-200 ease-out"
                            enter-from-class="opacity-0 translate-y-2 scale-95"
                            enter-to-class="opacity-100 translate-y-0 scale-100"
                            leave-active-class="transition duration-150 ease-in"
                            leave-from-class="opacity-100 translate-y-0 scale-100"
                            leave-to-class="opacity-0 translate-y-2 scale-95"
                        >
                            <div
                                v-if="isNewsDropdownOpen"
                                class="absolute left-0 top-full pt-2 z-50 w-72 sm:w-80"
                            >
                                <div class="bg-white/98 backdrop-blur-xl rounded-lg shadow-2xl border border-slate-200/90 p-2 space-y-0.5">
                                    <div class="px-3 py-1.5 border-b border-slate-100 mb-1 flex items-center justify-between">
                                        <div>
                                            <span class="text-[10px] font-bold text-teal-800 uppercase tracking-wider block">
                                                Warta 6 Bidang
                                            </span>
                                            <span class="text-[11px] text-slate-500">
                                                Majalah & Berita Daerah
                                            </span>
                                        </div>
                                        <Link
                                            href="/berita"
                                            class="dropdown-item-gloss text-[10px] font-bold text-teal-700 hover:text-white bg-teal-50 hover:bg-[#065F46] px-2 py-1 rounded-sm transition-all"
                                            @click="isNewsDropdownOpen = false"
                                        >
                                            Semua Berita
                                        </Link>
                                    </div>

                                    <template v-for="sub in newsSubMenus" :key="sub.name">
                                        <Link
                                            :href="sub.href"
                                            class="dropdown-item-gloss flex items-start gap-3 p-2.5 rounded-md hover:bg-emerald-50/90 transition-all duration-200 group/item"
                                            :class="{ 'bg-teal-50 text-teal-900': page.url === sub.href }"
                                            @click="isNewsDropdownOpen = false"
                                        >
                                            <div class="w-7 h-7 rounded-sm bg-teal-50 text-teal-700 group-hover/item:bg-[#065F46] group-hover/item:text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                                <component :is="sub.icon" class="w-3.5 h-3.5" />
                                            </div>
                                            <div class="space-y-0.5">
                                                <div class="text-xs font-bold text-slate-900 group-hover/item:text-[#024425] transition-colors flex items-center gap-1.5">
                                                    <span>{{ sub.name }}</span>
                                                </div>
                                                <p class="text-[10px] text-slate-500 leading-tight">
                                                    {{ sub.desc }}
                                                </p>
                                            </div>
                                        </Link>
                                    </template>
                                </div>
                            </div>
                        </Transition>
                    </div>

                    <!-- Menu Penghargaan -->
                    <Link
                        href="/penghargaan"
                        :class="[
                            page.url.startsWith('/penghargaan')
                                ? 'text-teal-900 font-bold bg-emerald-50/90'
                                : 'text-slate-700 hover:text-emerald-900 hover:bg-emerald-50/80 font-semibold',
                            'nav-gloss px-3.5 py-2 rounded-md text-xs transition-all duration-200',
                        ]"
                    >
                        Penghargaan
                    </Link>

                    <!-- Dropdown Menu Laporan -->
                    <div
                        class="relative"
                        @mouseenter="isReportDropdownOpen = true"
                        @mouseleave="isReportDropdownOpen = false"
                    >
                        <button
                            type="button"
                            :data-open="isReportDropdownOpen"
                            @click="isReportDropdownOpen = !isReportDropdownOpen"
                            :class="[
                                page.url.startsWith('/laporan') || isReportDropdownOpen
                                    ? 'text-teal-900 font-bold bg-emerald-50/90'
                                    : 'text-slate-700 hover:text-emerald-900 hover:bg-emerald-50/80 font-semibold',
                                'nav-gloss px-3.5 py-2 rounded-md text-xs transition-all duration-200 flex items-center gap-1.5 cursor-pointer',
                            ]"
                        >
                            <span>Laporan</span>
                            <ChevronDown
                                class="w-3.5 h-3.5 transition-transform duration-200"
                                :class="{ 'rotate-180 text-emerald-700': isReportDropdownOpen }"
                            />
                        </button>

                        <!-- Dropdown Sub-Menu Card -->
                        <Transition
                            enter-active-class="transition duration-200 ease-out"
                            enter-from-class="opacity-0 translate-y-2 scale-95"
                            enter-to-class="opacity-100 translate-y-0 scale-100"
                            leave-active-class="transition duration-150 ease-in"
                            leave-from-class="opacity-100 translate-y-0 scale-100"
                            leave-to-class="opacity-0 translate-y-2 scale-95"
                        >
                            <div
                                v-if="isReportDropdownOpen"
                                class="absolute right-0 top-full pt-2 z-50 w-72 sm:w-80"
                            >
                                <div class="bg-white/98 backdrop-blur-xl rounded-lg shadow-2xl border border-slate-200/90 p-2 space-y-0.5">
                                    <div class="px-3 py-1.5 border-b border-slate-100 mb-1">
                                        <span class="text-[10px] font-bold text-teal-800 uppercase tracking-wider block">
                                            Laporan & Akuntabilitas
                                        </span>
                                        <span class="text-[11px] text-slate-500">
                                            Pengukuran Kinerja, Inovasi & Keuangan
                                        </span>
                                    </div>

                                    <template v-for="sub in reportSubMenus" :key="sub.name">
                                        <Link
                                            :href="sub.href"
                                            class="dropdown-item-gloss flex items-start gap-3 p-2.5 rounded-md hover:bg-emerald-50/90 transition-all duration-200 group/item"
                                            :class="{ 'bg-teal-50 text-teal-900': page.url === sub.href }"
                                            @click="isReportDropdownOpen = false"
                                        >
                                            <div class="w-7 h-7 rounded-sm bg-teal-50 text-teal-700 group-hover/item:bg-[#065F46] group-hover/item:text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                                <component :is="sub.icon" class="w-3.5 h-3.5" />
                                            </div>
                                            <div class="space-y-0.5">
                                                <div class="text-xs font-bold text-slate-900 group-hover/item:text-[#024425] transition-colors flex items-center gap-1.5">
                                                    <span>{{ sub.name }}</span>
                                                </div>
                                                <p class="text-[10px] text-slate-500 leading-tight">
                                                    {{ sub.desc }}
                                                </p>
                                            </div>
                                        </Link>
                                    </template>
                                </div>
                            </div>
                        </Transition>
                    </div>

                    <!-- Dropdown Menu Layanan & Aksi Cepat (Consolidated) -->
                    <div
                        class="relative"
                        @mouseenter="isServiceDropdownOpen = true"
                        @mouseleave="isServiceDropdownOpen = false"
                    >
                        <button
                            type="button"
                            :data-open="isServiceDropdownOpen"
                            @click="isServiceDropdownOpen = !isServiceDropdownOpen"
                            :class="[
                                page.url.startsWith('/layanan') || page.url.startsWith('/audit-sppg') || isServiceDropdownOpen
                                    ? 'bg-[#024425] text-white shadow-sm'
                                    : 'bg-[#065F46] text-white hover:bg-[#024425]',
                                'nav-gloss px-4 py-2 rounded-md text-xs font-bold transition-all duration-200 flex items-center gap-1.5 cursor-pointer shadow-xs',
                            ]"
                        >
                            <span>Layanan</span>
                            <ChevronDown
                                class="w-3.5 h-3.5 transition-transform duration-200 text-emerald-200"
                                :class="{ 'rotate-180 text-white': isServiceDropdownOpen }"
                            />
                        </button>

                        <!-- Dropdown Sub-Menu Card -->
                        <Transition
                            enter-active-class="transition duration-200 ease-out"
                            enter-from-class="opacity-0 translate-y-2 scale-95"
                            enter-to-class="opacity-100 translate-y-0 scale-100"
                            leave-active-class="transition duration-150 ease-in"
                            leave-from-class="opacity-100 translate-y-0 scale-100"
                            leave-to-class="opacity-0 translate-y-2 scale-95"
                        >
                            <div
                                v-if="isServiceDropdownOpen"
                                class="absolute right-0 top-full pt-2 z-50 w-80"
                            >
                                <div class="bg-white/98 backdrop-blur-xl rounded-lg shadow-2xl border border-slate-200/90 p-2 space-y-0.5">
                                    <div class="px-3 py-1.5 border-b border-slate-100 mb-1">
                                        <span class="text-[10px] font-bold text-[#065F46] uppercase tracking-wider block">
                                            Layanan & Aksi Cepat
                                        </span>
                                        <span class="text-[11px] text-slate-500">
                                            Layanan, Pengajuan Data, RKPD & Audit SPPG
                                        </span>
                                    </div>

                                    <template v-for="sub in serviceSubMenus" :key="sub.name">
                                        <Link
                                            :href="sub.href"
                                            class="dropdown-item-gloss flex items-start gap-3 p-2.5 rounded-md hover:bg-emerald-50/90 transition-all duration-200 group/item"
                                            :class="{ 'bg-teal-50 text-teal-900': page.url === sub.href }"
                                            @click="isServiceDropdownOpen = false"
                                        >
                                            <div class="w-7 h-7 rounded-sm bg-emerald-50 text-[#065F46] group-hover/item:bg-[#065F46] group-hover/item:text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                                <component :is="sub.icon" class="w-3.5 h-3.5" />
                                            </div>
                                            <div class="space-y-0.5 flex-1">
                                                <div class="text-xs font-bold text-slate-900 group-hover/item:text-[#024425] transition-colors flex items-center gap-1.5">
                                                    <span>{{ sub.name }}</span>
                                                    <span
                                                        v-if="sub.badge"
                                                        class="text-[9px] font-black px-1.5 py-0.5 rounded-xs bg-emerald-100 text-emerald-800 group-hover/item:bg-[#024425] group-hover/item:text-white transition-colors"
                                                    >
                                                        {{ sub.badge }}
                                                    </span>
                                                </div>
                                                <p class="text-[10px] text-slate-500 leading-tight">
                                                    {{ sub.desc }}
                                                </p>
                                            </div>
                                        </Link>
                                    </template>
                                </div>
                            </div>
                        </Transition>
                    </div>
                </nav>

                <!-- Mobile Hamburger Toggle -->
                <button
                    type="button"
                    aria-label="Buka Menu Navigasi"
                    class="lg:hidden p-2 text-slate-600 hover:text-slate-900 rounded-md cursor-pointer"
                    @click="isMobileMenuOpen = true"
                >
                    <Menu class="w-6 h-6" />
                </button>
            </div>
        </header>

        <!-- Pita Ucapan Hari Besar (Hanya tampil saat Tema Event aktif manual atau sesuai jadwal WIB) -->
        <div
            v-if="resolvedHeaderTheme.theme_key && resolvedHeaderTheme.theme_key !== 'default' && resolvedHeaderTheme.greeting"
            :class="[
                activeHeaderThemeStyle.accentRibbonBg,
                activeHeaderThemeStyle.accentRibbonText,
                'px-4 sm:px-8 py-2 text-center text-[11px] sm:text-xs font-bold tracking-wide flex items-center justify-center gap-2 border-b border-black/10',
            ]"
            role="status"
        >
            <span class="w-2 h-2 rounded-full shrink-0" :style="{ backgroundColor: activeHeaderThemeStyle.accentDot }" />
            <span>{{ resolvedHeaderTheme.greeting }}</span>
            <span class="w-2 h-2 rounded-full shrink-0" :style="{ backgroundColor: activeHeaderThemeStyle.accentDot }" />
        </div>

        <!-- Running Information Ticker Box (Dynamic from MariaDB) -->
        <div
            v-if="dynamicRunningTexts.length > 0"
            class="bg-[#024425] border-b border-emerald-900/80 px-4 sm:px-8 py-2.5"
            role="region"
            aria-label="Informasi Terkini BAPPERIDA Kabupaten Pringsewu"
        >
            <div class="max-w-7xl mx-auto flex items-center gap-3 rounded-md bg-[#065F46] border border-emerald-700/60 p-1.5 pr-3 shadow-xs overflow-hidden">
                <!-- Left Badge -->
                <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-[#024425] text-white text-[11px] font-bold tracking-wide uppercase shrink-0 shadow-2xs">
                    <Megaphone class="w-3.5 h-3.5 text-amber-300 shrink-0" />
                    <span>{{ activeLang === 'en' ? 'Latest Info' : 'Info Terkini' }}</span>
                </div>

                <!-- Marquee Track -->
                <div class="marquee-wrapper relative flex-1 overflow-hidden">
                    <div class="pointer-events-none absolute inset-y-0 left-0 w-6 bg-gradient-to-r from-[#065F46] to-transparent z-10" />
                    <div class="pointer-events-none absolute inset-y-0 right-0 w-6 bg-gradient-to-l from-[#065F46] to-transparent z-10" />

                    <div class="animate-bapperida-marquee items-center">
                        <!-- Copy 1 -->
                        <div class="flex items-center shrink-0">
                            <span
                                v-for="(item, idx) in dynamicRunningTexts"
                                :key="`ticker-a-${item.id}-${idx}`"
                                class="inline-flex items-center text-xs font-medium text-white/95 whitespace-nowrap"
                            >
                                <a
                                    v-if="item.link_url && (item.link_url.startsWith('http://') || item.link_url.startsWith('https://'))"
                                    :href="item.link_url"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="hover:underline hover:text-amber-200 transition-colors"
                                >
                                    {{ item.content }}
                                </a>
                                <Link
                                    v-else-if="item.link_url"
                                    :href="item.link_url"
                                    class="hover:underline hover:text-amber-200 transition-colors"
                                >
                                    {{ item.content }}
                                </Link>
                                <span v-else>{{ item.content }}</span>
                                <span class="mx-6 w-1.5 h-1.5 rounded-full bg-amber-300 shrink-0" aria-hidden="true" />
                            </span>
                        </div>
                        <!-- Copy 2 (seamless loop) -->
                        <div class="flex items-center shrink-0" aria-hidden="true">
                            <span
                                v-for="(item, idx) in dynamicRunningTexts"
                                :key="`ticker-b-${item.id}-${idx}`"
                                class="inline-flex items-center text-xs font-medium text-white/95 whitespace-nowrap"
                            >
                                <span>{{ item.content }}</span>
                                <span class="mx-6 w-1.5 h-1.5 rounded-full bg-amber-300 shrink-0" />
                            </span>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <!-- Mobile Drawer Menu -->
        <div
            v-if="isMobileMenuOpen"
            class="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs lg:hidden transition-opacity"
            @click="isMobileMenuOpen = false"
        />

        <div
            :class="[
                isMobileMenuOpen ? 'translate-x-0' : 'translate-x-full',
                'fixed inset-y-0 right-0 z-50 w-80 bg-white shadow-2xl p-6 transition-transform duration-300 ease-in-out lg:hidden flex flex-col justify-between overflow-y-auto',
            ]"
        >
            <div class="space-y-5">
                <div class="flex items-center justify-between pb-4 border-b border-slate-100">
                    <div class="flex items-center gap-2.5">
                        <img
                            src="/images/logo_pringsewu.png"
                            alt="Logo Kabupaten Pringsewu"
                            class="w-8 h-10 object-contain drop-shadow-xs"
                        />
                        <div class="flex flex-col">
                            <span class="text-xs font-bold text-slate-900">BAPPERIDA</span>
                            <span class="text-[10px] text-teal-800 font-semibold">Kab. Pringsewu</span>
                        </div>
                    </div>
                    <button
                        type="button"
                        aria-label="Tutup Menu Navigasi"
                        class="p-1.5 text-slate-400 hover:text-slate-600 rounded-md cursor-pointer"
                        @click="isMobileMenuOpen = false"
                    >
                        <X class="w-5 h-5" />
                    </button>
                </div>

                <!-- Navigation List with Mobile Profil Accordion -->
                <div class="space-y-1">
                    <Link
                        href="/"
                        class="block px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors"
                        @click="isMobileMenuOpen = false"
                    >
                        Beranda
                    </Link>

                    <!-- Mobile Profil Accordion -->
                    <div class="space-y-1">
                        <button
                            type="button"
                            @click="isMobileProfileOpen = !isMobileProfileOpen"
                            class="w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors cursor-pointer"
                        >
                            <span>Profil</span>
                            <ChevronDown
                                class="w-4 h-4 transition-transform duration-200"
                                :class="{ 'rotate-180 text-teal-700': isMobileProfileOpen }"
                            />
                        </button>

                        <div v-show="isMobileProfileOpen" class="pl-2 pr-1 py-1 space-y-1 bg-slate-50/80 rounded-xl">
                            <template v-for="sub in profileSubMenus" :key="sub.name">
                                <Link
                                    :href="sub.href"
                                    class="flex items-center gap-2 px-3 py-2 rounded-lg text-xs font-medium text-slate-600 hover:text-teal-800 hover:bg-white transition-colors"
                                    :class="{ 'text-teal-800 font-bold bg-white shadow-2xs': page.url === sub.href }"
                                    @click="isMobileMenuOpen = false"
                                >
                                    <component :is="sub.icon" class="w-3.5 h-3.5 text-teal-700 shrink-0" />
                                    <span>{{ sub.name }}</span>
                                </Link>
                            </template>
                        </div>
                    </div>

                    <!-- Mobile Accordion Dokumen -->
                    <div class="space-y-1">
                        <button
                            type="button"
                            @click="isMobileDocumentOpen = !isMobileDocumentOpen"
                            class="w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors cursor-pointer"
                        >
                            <span>Dokumen</span>
                            <ChevronDown
                                class="w-4 h-4 transition-transform duration-200"
                                :class="{ 'rotate-180 text-teal-700': isMobileDocumentOpen }"
                            />
                        </button>

                        <div v-show="isMobileDocumentOpen" class="pl-2 pr-1 py-1 space-y-1 bg-slate-50/80 rounded-xl">
                            <template v-for="sub in documentSubMenus" :key="sub.name">
                                <Link
                                    :href="sub.href"
                                    class="flex items-center gap-2 px-3 py-2 rounded-lg text-xs font-medium text-slate-600 hover:text-teal-800 hover:bg-white transition-colors"
                                    :class="{ 'text-teal-800 font-bold bg-white shadow-2xs': page.url === sub.href }"
                                    @click="isMobileMenuOpen = false"
                                >
                                    <component :is="sub.icon" class="w-3.5 h-3.5 text-teal-700 shrink-0" />
                                    <span>{{ sub.name }}</span>
                                </Link>
                            </template>
                        </div>
                    </div>

                    <!-- Mobile Accordion Berita 6 Bidang -->
                    <div class="space-y-1">
                        <button
                            type="button"
                            @click="isMobileNewsOpen = !isMobileNewsOpen"
                            class="w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors cursor-pointer"
                        >
                            <span>Berita</span>
                            <ChevronDown
                                class="w-4 h-4 transition-transform duration-200"
                                :class="{ 'rotate-180 text-teal-700': isMobileNewsOpen }"
                            />
                        </button>

                        <div v-show="isMobileNewsOpen" class="pl-2 pr-1 py-1 space-y-1 bg-slate-50/80 rounded-xl">
                            <Link
                                href="/berita"
                                class="flex items-center justify-between px-3 py-2 rounded-lg text-xs font-bold text-teal-900 bg-teal-100/60 hover:bg-teal-100 transition-colors mb-1"
                                @click="isMobileMenuOpen = false"
                            >
                                <span>Semua Berita & Majalah</span>
                                <ChevronRight class="w-3.5 h-3.5" />
                            </Link>
                            <template v-for="sub in newsSubMenus" :key="sub.name">
                                <Link
                                    :href="sub.href"
                                    class="flex items-center gap-2 px-3 py-2 rounded-lg text-xs font-medium text-slate-600 hover:text-teal-800 hover:bg-white transition-colors"
                                    :class="{ 'text-teal-800 font-bold bg-white shadow-2xs': page.url === sub.href }"
                                    @click="isMobileMenuOpen = false"
                                >
                                    <component :is="sub.icon" class="w-3.5 h-3.5 text-teal-700 shrink-0" />
                                    <span>{{ sub.name }}</span>
                                </Link>
                            </template>
                        </div>
                    </div>

                    <!-- Mobile Penghargaan Link -->
                    <Link
                        href="/penghargaan"
                        class="block px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors"
                        :class="{ 'text-teal-800 font-bold bg-teal-50/80': page.url.startsWith('/penghargaan') }"
                        @click="isMobileMenuOpen = false"
                    >
                        Penghargaan
                    </Link>

                    <!-- Mobile Accordion Laporan -->
                    <div class="space-y-1">
                        <button
                            type="button"
                            @click="isMobileReportOpen = !isMobileReportOpen"
                            class="w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors cursor-pointer"
                        >
                            <span>Laporan</span>
                            <ChevronDown
                                class="w-4 h-4 transition-transform duration-200"
                                :class="{ 'rotate-180 text-teal-700': isMobileReportOpen }"
                            />
                        </button>

                        <div v-show="isMobileReportOpen" class="pl-2 pr-1 py-1 space-y-1 bg-slate-50/80 rounded-xl">
                            <template v-for="sub in reportSubMenus" :key="sub.name">
                                <Link
                                    :href="sub.href"
                                    class="flex items-center gap-2 px-3 py-2 rounded-lg text-xs font-medium text-slate-600 hover:text-teal-800 hover:bg-white transition-colors"
                                    :class="{ 'text-teal-800 font-bold bg-white shadow-2xs': page.url === sub.href }"
                                    @click="isMobileMenuOpen = false"
                                >
                                    <component :is="sub.icon" class="w-3.5 h-3.5 text-teal-700 shrink-0" />
                                    <span>{{ sub.name }}</span>
                                </Link>
                            </template>
                        </div>
                    </div>

                    <!-- Mobile Accordion Layanan -->
                    <div class="space-y-1">
                        <button
                            type="button"
                            @click="isMobileServiceOpen = !isMobileServiceOpen"
                            class="w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-semibold text-slate-700 hover:bg-teal-50 hover:text-teal-800 transition-colors cursor-pointer"
                        >
                            <span>Layanan</span>
                            <ChevronDown
                                class="w-4 h-4 transition-transform duration-200"
                                :class="{ 'rotate-180 text-teal-700': isMobileServiceOpen }"
                            />
                        </button>

                        <div v-show="isMobileServiceOpen" class="pl-2 pr-1 py-1 space-y-1 bg-slate-50/80 rounded-xl">
                            <template v-for="sub in serviceSubMenus" :key="sub.name">
                                <Link
                                    :href="sub.href"
                                    class="flex items-center justify-between gap-2 px-3 py-2 rounded-lg text-xs font-medium text-slate-600 hover:text-teal-800 hover:bg-white transition-colors"
                                    :class="{ 'text-teal-800 font-bold bg-white shadow-2xs': page.url === sub.href }"
                                    @click="isMobileMenuOpen = false"
                                >
                                    <span class="flex items-center gap-2 min-w-0">
                                        <component :is="sub.icon" class="w-3.5 h-3.5 text-teal-700 shrink-0" />
                                        <span class="truncate">{{ sub.name }}</span>
                                    </span>
                                    <span
                                        v-if="sub.badge"
                                        class="text-[9px] font-black px-1.5 py-0.5 rounded-full bg-emerald-100 text-emerald-800 shrink-0"
                                    >
                                        {{ sub.badge }}
                                    </span>
                                </Link>
                            </template>
                        </div>
                    </div>
                </div>

                <!-- External Links in Drawer -->
                <div class="pt-4 border-t border-slate-100 space-y-1.5">
                    <span class="text-[10px] uppercase font-bold text-slate-400 px-3 block">
                        Tautan Pemerintah
                    </span>
                    <a
                        v-for="link in externalLinks"
                        :key="link.name"
                        :href="link.href"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="flex items-center justify-between px-3.5 py-2 rounded-xl text-xs text-slate-600 hover:text-teal-800 hover:bg-slate-50"
                    >
                        <span>{{ link.name }}</span>
                        <ExternalLink class="w-3 h-3 opacity-50" />
                    </a>
                </div>
            </div>

            <!-- Drawer Bottom -->
            <div class="pt-4 border-t border-slate-100">
                <Link
                    href="/auth/signin"
                    class="w-full flex items-center justify-center gap-2 py-2.5 px-4 rounded-xl text-xs font-semibold text-slate-600 bg-slate-100 hover:bg-slate-200 cursor-pointer"
                    @click="isMobileMenuOpen = false"
                >
                    <LogIn class="w-3.5 h-3.5" />
                    Login
                </Link>
            </div>
        </div>

        <!-- Main Content -->
        <main class="flex-1">
            <slot />
        </main>

        <!-- Official Footer (Soft, Bright Editorial Government Design — Dynamic CMS) -->
        <footer class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-emerald-50/45 text-slate-600 pt-14 pb-9 border-t-2 border-[#024425]/15">
            <!-- Subtle Tapis Lampung Texture -->
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-[0.07] pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-10">
                <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-8 lg:gap-10">
                    <!-- Col 1: Instansi Brand -->
                    <div class="space-y-4">
                        <div class="flex items-center gap-3">
                            <img
                                src="/images/logo_pringsewu.png"
                                alt="Logo Kabupaten Pringsewu"
                                class="w-10 h-12 object-contain drop-shadow-xs shrink-0"
                            />
                            <div class="flex flex-col">
                                <span class="text-base font-extrabold text-[#024425] tracking-tight leading-tight">
                                    {{ footerConfig.brand_title }}
                                </span>
                                <span class="text-[11px] font-bold text-[#006c3a] tracking-wide uppercase">
                                    {{ footerConfig.brand_subtitle }}
                                </span>
                            </div>
                        </div>
                        <p class="text-xs text-slate-600 leading-relaxed">
                            {{ footerConfig.description }}
                        </p>
                    </div>

                    <!-- Col 2: Kontak Resmi -->
                    <div class="space-y-3.5">
                        <h4 class="text-sm font-extrabold text-[#024425] tracking-tight">
                            Kontak &amp; Lokasi
                        </h4>
                        <div class="space-y-2.5 text-xs text-slate-600 leading-relaxed">
                            <p v-if="footerConfig.address" class="flex items-start gap-2.5">
                                <span class="w-6 h-6 rounded-md bg-emerald-50 border border-emerald-200/70 text-[#006c3a] flex items-center justify-center shrink-0 mt-0.5">
                                    <MapPin class="w-3.5 h-3.5" />
                                </span>
                                <span>{{ footerConfig.address }}</span>
                            </p>
                            <p v-if="footerConfig.phone" class="flex items-center gap-2.5">
                                <span class="w-6 h-6 rounded-md bg-emerald-50 border border-emerald-200/70 text-[#006c3a] flex items-center justify-center shrink-0">
                                    <Phone class="w-3.5 h-3.5" />
                                </span>
                                <span class="font-medium text-slate-700">{{ footerConfig.phone }}</span>
                            </p>
                            <p v-if="footerConfig.email" class="flex items-center gap-2.5">
                                <span class="w-6 h-6 rounded-md bg-emerald-50 border border-emerald-200/70 text-[#006c3a] flex items-center justify-center shrink-0">
                                    <Mail class="w-3.5 h-3.5" />
                                </span>
                                <a :href="`mailto:${footerConfig.email}`" class="hover:text-[#024425] font-medium transition-colors">
                                    {{ footerConfig.email }}
                                </a>
                            </p>
                            <p v-if="footerConfig.instagram_label" class="flex items-center gap-2.5">
                                <span class="w-6 h-6 rounded-md bg-rose-50 border border-rose-200/70 text-rose-600 flex items-center justify-center shrink-0">
                                    <Instagram class="w-3.5 h-3.5" />
                                </span>
                                <a :href="footerConfig.instagram_url" target="_blank" rel="noopener noreferrer" class="hover:text-[#024425] font-medium transition-colors">
                                    Instagram: {{ footerConfig.instagram_label }}
                                </a>
                            </p>
                            <p v-if="footerConfig.youtube_label" class="flex items-center gap-2.5">
                                <span class="w-6 h-6 rounded-md bg-red-50 border border-red-200/70 text-red-600 flex items-center justify-center shrink-0">
                                    <Youtube class="w-3.5 h-3.5" />
                                </span>
                                <a :href="footerConfig.youtube_url" target="_blank" rel="noopener noreferrer" class="hover:text-[#024425] font-medium transition-colors">
                                    YouTube: {{ footerConfig.youtube_label }}
                                </a>
                            </p>
                        </div>
                    </div>

                    <!-- Col 3: Layanan & Tautan Cepat -->
                    <div class="space-y-3.5">
                        <h4 class="text-sm font-extrabold text-[#024425] tracking-tight">
                            Layanan Publik
                        </h4>
                        <ul class="space-y-2 text-xs text-slate-600">
                            <li v-for="(item, idx) in footerConfig.service_links" :key="`svc-${idx}`">
                                <a
                                    v-if="item.is_external"
                                    :href="item.url"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="hover:text-[#024425] hover:translate-x-0.5 transition-all flex items-center gap-1.5 font-medium"
                                >
                                    <ChevronRight class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                    <span>{{ item.label }}</span>
                                </a>
                                <Link
                                    v-else
                                    :href="item.url"
                                    class="hover:text-[#024425] hover:translate-x-0.5 transition-all flex items-center gap-1.5 font-medium"
                                >
                                    <ChevronRight class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                    <span>{{ item.label }}</span>
                                </Link>
                            </li>
                        </ul>
                    </div>

                    <!-- Col 4: Integrasi Daerah -->
                    <div class="space-y-3.5">
                        <h4 class="text-sm font-extrabold text-[#024425] tracking-tight">
                            Portal Terintegrasi
                        </h4>
                        <div class="space-y-2 text-xs">
                            <a
                                v-for="(link, idx) in footerConfig.portal_links"
                                :key="`portal-${idx}`"
                                :href="link.url"
                                :target="link.is_external ? '_blank' : undefined"
                                :rel="link.is_external ? 'noopener noreferrer' : undefined"
                                class="flex items-center justify-between px-3 py-2.5 rounded-lg bg-white/90 hover:bg-emerald-50/70 text-slate-700 hover:text-[#024425] border border-slate-200/80 hover:border-[#006c3a]/40 shadow-2xs transition-all font-medium"
                            >
                                <span>{{ link.label }}</span>
                                <ExternalLink class="w-3.5 h-3.5 text-[#006c3a]/70 shrink-0" />
                            </a>
                        </div>
                    </div>
                </div>

                <!-- Bottom Copyright (Clean, Tanpa Kredit Sisi Kanan) -->
                <div class="pt-6 border-t border-slate-200/80 text-center sm:text-left text-xs text-slate-500">
                    <span>{{ footerConfig.copyright_text }}</span>
                </div>
            </div>
        </footer>

        <!-- Thumb-Friendly Quick Access Bottom Navigation Bar for Mobile -->
        <nav class="md:hidden fixed bottom-0 inset-x-0 z-40 bg-white/95 backdrop-blur-md border-t border-slate-200/80 shadow-lg px-2 py-1.5 grid grid-cols-5 items-center">
            <Link
                href="/"
                :class="page.url === '/' ? 'text-[#024425] font-bold' : 'text-slate-500'"
                class="flex flex-col items-center justify-center gap-1 py-1 px-1 text-[10px] cursor-pointer"
            >
                <Home class="w-5 h-5" />
                <span>Beranda</span>
            </Link>
            <Link
                href="/layanan"
                :class="page.url.startsWith('/layanan') ? 'text-[#024425] font-bold' : 'text-slate-500'"
                class="flex flex-col items-center justify-center gap-1 py-1 px-1 text-[10px] cursor-pointer"
            >
                <Inbox class="w-5 h-5" />
                <span>Layanan</span>
            </Link>
            <button
                type="button"
                aria-label="Buka Menu Lengkap"
                @click="isMobileMenuOpen = true"
                class="flex flex-col items-center justify-center gap-1 py-1 px-1 text-[10px] text-[#024425] font-bold cursor-pointer"
            >
                <span class="w-8 h-8 -mt-1 rounded-md bg-[#024425] text-white flex items-center justify-center shadow-sm">
                    <Menu class="w-4 h-4" />
                </span>
                <span>Menu</span>
            </button>
            <Link
                href="/berita"
                :class="page.url.startsWith('/berita') ? 'text-[#024425] font-bold' : 'text-slate-500'"
                class="flex flex-col items-center justify-center gap-1 py-1 px-1 text-[10px] cursor-pointer"
            >
                <Newspaper class="w-5 h-5" />
                <span>Berita</span>
            </Link>
            <Link
                href="/profil/bapperida"
                :class="page.url.startsWith('/profil') ? 'text-[#024425] font-bold' : 'text-slate-500'"
                class="flex flex-col items-center justify-center gap-1 py-1 px-1 text-[10px] cursor-pointer"
            >
                <Building2 class="w-5 h-5" />
                <span>Profil</span>
            </Link>
        </nav>
    </div>
</template>

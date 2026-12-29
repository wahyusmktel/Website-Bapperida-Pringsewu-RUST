<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { confirmAction } from '@/lib/swal';
import { notify } from '@/lib/toast';
import {
    LayoutDashboard,
    ChevronDown,
    ChevronRight,
    Home,
    Globe,
    Megaphone,
    Image as ImageIcon,
    LayoutGrid,
    Building2,
    Compass,
    Network,
    FileCheck,
    Users,
    BarChart3,
    PhoneCall,
    FileText,
    Newspaper,
    Calendar,
    Map as MapIcon,
    Flag,
    Sprout,
    Activity,
    Award,
    TrendingUp,
    Inbox,
    MessageSquare,
    MessageSquareHeart,
    ClipboardCheck,
    UserCog,
    Search,
    ShieldCheck,
    User,
    Settings,
    LogOut,
    ExternalLink,
    X,
} from 'lucide-vue-next';

export interface BreadcrumbItem {
    label: string;
    href?: string;
}

interface NavChild {
    name: string;
    href: string;
    icon: unknown;
    badge?: string;
}

interface NavGroup {
    id: string;
    label: string;
    icon: unknown;
    children: NavChild[];
}

interface Props {
    title?: string;
    breadcrumbs?: BreadcrumbItem[];
}

const props = defineProps<Props>();

const page = usePage();
const authUser = computed(() => {
    const auth = page.props.auth as { user?: { id?: string; name?: string; email?: string; role?: string } } | undefined;
    return auth?.user;
});

const userInitials = computed(() => {
    const name = authUser.value?.name?.trim() || 'AD';
    const parts = name.split(/\s+/);
    if (parts.length >= 2) {
        return (parts[0][0] + parts[1][0]).toUpperCase();
    }
    return name.slice(0, 2).toUpperCase();
});

const resolvedBreadcrumbs = computed<BreadcrumbItem[]>(() => {
    if (props.breadcrumbs && props.breadcrumbs.length > 0) {
        return props.breadcrumbs;
    }
    return [
        { label: 'Admin', href: '/admin/dashboard' },
        { label: props.title || 'Dashboard' },
    ];
});

// Sidebar state (desktop show/hide + mobile drawer)
const isSidebarOpen = ref(true);
const isMobileSidebarOpen = ref(false);
const isProfileMenuOpen = ref(false);
const profileMenuRef = ref<HTMLElement | null>(null);

const navGroups: NavGroup[] = [
    {
        id: 'beranda',
        label: 'Pengelolaan Beranda',
        icon: LayoutGrid,
        children: [
            { name: 'Topbar & Sosial Media', href: '/admin/beranda/topbar', icon: Globe },
            { name: 'Teks Berjalan', href: '/admin/beranda/teks-berjalan', icon: Megaphone },
            { name: 'Hero Slider', href: '/admin/beranda/hero-slider', icon: ImageIcon },
            { name: 'Menu Shortcut (16 Ikon)', href: '/admin/beranda/shortcut', icon: LayoutGrid },
            { name: 'Statistik & Grafik Beranda', href: '/admin/beranda/statistik', icon: BarChart3 },
            { name: 'Loader Animasi Website', href: '/admin/beranda/loader', icon: Activity },
            { name: 'Footer Website', href: '/admin/beranda/footer', icon: LayoutGrid },
        ],
    },
    {
        id: 'profil',
        label: 'Profil & Kelembagaan',
        icon: Building2,
        children: [
            { name: 'Profil Bapperida', href: '/admin/profil/bapperida', icon: Building2 },
            { name: 'Visi & Misi', href: '/admin/profil/visi-misi', icon: Compass },
            { name: 'Struktur Organisasi', href: '/admin/profil/struktur-organisasi', icon: Network },
            { name: 'Tugas Pokok & Fungsi', href: '/admin/profil/tupoksi', icon: FileCheck },
            { name: 'Profil Pejabat', href: '/admin/profil/pejabat', icon: Users },
            { name: 'Statistik Pegawai', href: '/admin/profil/statistik-pegawai', icon: BarChart3 },
            { name: 'Kontak & Sosial Media', href: '/admin/profil/kontak', icon: PhoneCall },
        ],
    },
    {
        id: 'publikasi',
        label: 'Publikasi & Konten',
        icon: Newspaper,
        children: [
            { name: 'Dokumen Daerah', href: '/admin/dokumen', icon: FileText },
            { name: 'Berita 6 Bidang', href: '/admin/berita', icon: Newspaper },
            { name: 'Moderasi Komentar', href: '/admin/komentar', icon: MessageSquare },
            { name: 'Agenda Kegiatan', href: '/admin/agenda', icon: Calendar },
            { name: 'Capaian Pembangunan', href: '/admin/capaian-pembangunan', icon: TrendingUp },
            { name: 'Prioritas Daerah', href: '/admin/prioritas-daerah', icon: Compass },
            { name: 'Prioritas Nasional', href: '/admin/prioritas-nasional', icon: Flag },
            { name: 'Potensi Daerah', href: '/admin/potensi-daerah', icon: Sprout },
            { name: 'SDGs Daerah (17 Tujuan)', href: '/admin/sdgs-daerah', icon: Globe },
            { name: 'Percepatan Stunting', href: '/admin/stunting', icon: Activity },
            { name: 'Standar Pelayanan Minimal (SPM)', href: '/admin/spm', icon: FileCheck },
            { name: 'Penanggulangan Kemiskinan', href: '/admin/kemiskinan', icon: Users },
            { name: 'Riset & Inovasi (RIDA)', href: '/admin/riset-dan-inovasi', icon: Award },
            { name: 'SWARA BAPPERIDA (Podcast)', href: '/admin/swara-bapperida', icon: Megaphone },
            { name: 'WebGIS & Spasial', href: '/admin/gis', icon: MapIcon },
            { name: 'Penghargaan', href: '/admin/penghargaan', icon: Award },
            { name: 'Laporan & Indeks', href: '/admin/dokumen', icon: TrendingUp },
        ],
    },
    {
        id: 'layanan',
        label: 'Layanan & Audit',
        icon: Inbox,
        children: [
            { name: 'Halaman Layanan', href: '/admin/layanan/halaman', icon: Inbox },
            { name: 'Popup Pengajuan Data', href: '/admin/pengajuan-data/popup', icon: Inbox },
            { name: 'Survei IKM', href: '/admin/ikm', icon: MessageSquareHeart },
            { name: 'E-Musrenbang RKPD', href: '/admin/e-musrenbang', icon: ClipboardCheck },
            { name: 'Audit SPPG (MBG)', href: '#', icon: ClipboardCheck, badge: 'MBG' },
        ],
    },
    {
        id: 'sistem',
        label: 'Sistem & Keamanan',
        icon: ShieldCheck,
        children: [
            { name: 'Manajemen Pengguna', href: '/admin/pengguna', icon: UserCog },
            { name: 'Pengaturan SEO', href: '#', icon: Search },
            { name: 'Audit Trail', href: '#', icon: ShieldCheck },
            { name: 'Analisa & Audit Pencarian', href: '/admin/audit-pencarian', icon: Search },
        ],
    },
];

const visibleNavGroups = computed<NavGroup[]>(() => {
    const role = authUser.value?.role;
    if (role === 'admin_pekon' || role === 'admin_kecamatan') {
        return [
            {
                id: 'layanan',
                label: 'E-Musrenbang RKPD',
                icon: ClipboardCheck,
                children: [
                    { name: 'Daftar & Verifikasi Usulan', href: '/admin/e-musrenbang', icon: ClipboardCheck },
                    { name: 'Ajukan Usulan Baru', href: '/admin/e-musrenbang?tab=ajukan', icon: FileCheck },
                ],
            },
        ];
    }
    return navGroups;
});

// Treeview expanded group state
const openGroups = ref<Record<string, boolean>>({
    beranda: true,
    profil: false,
    publikasi: false,
    layanan: true,
    sistem: false,
});

const toggleGroup = (id: string) => {
    openGroups.value[id] = !openGroups.value[id];
};

const isRouteActive = (href: string): boolean => {
    if (href === '#') return false;
    return page.url === href || page.url.startsWith(`${href}/`);
};

const toggleSidebar = () => {
    if (window.innerWidth < 1024) {
        isMobileSidebarOpen.value = !isMobileSidebarOpen.value;
    } else {
        isSidebarOpen.value = !isSidebarOpen.value;
        try {
            localStorage.setItem('bapperida_admin_sidebar', isSidebarOpen.value ? 'open' : 'hidden');
        } catch {
            // ignore storage errors
        }
    }
};

const handlePlaceholderClick = (label: string) => {
    notify.info(
        `Modul ${label}`,
        'Modul pengelolaan konten ini akan segera dibangun pada tahap berikutnya.'
    );
    isMobileSidebarOpen.value = false;
};

const handleProfileAction = (label: string) => {
    isProfileMenuOpen.value = false;
    notify.info(label, 'Halaman pengaturan profil & akun akan tersedia pada tahap Sistem & Keamanan.');
};

const handleLogout = async () => {
    isProfileMenuOpen.value = false;

    const confirmed = await confirmAction({
        title: 'Konfirmasi Keluar',
        text: 'Apakah Anda yakin ingin mengakhiri sesi administrator saat ini?',
        confirmButtonText: 'Ya, Keluar',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });

    if (confirmed) {
        notify.info('Mengakhiri sesi...', 'Anda akan diarahkan ke halaman login.');
        router.post('/admin/logout');
    }
};

const handleDocumentClick = (event: MouseEvent) => {
    if (profileMenuRef.value && !profileMenuRef.value.contains(event.target as Node)) {
        isProfileMenuOpen.value = false;
    }
};

const handleKeydown = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
        isProfileMenuOpen.value = false;
        isMobileSidebarOpen.value = false;
    }
};

onMounted(() => {
    // Defense-in-Depth Frontend RBAC Guard (menguatkan middleware backend require_super_admin)
    const role = authUser.value?.role;
    if (role && role !== 'super_admin') {
        const path = window.location.pathname;
        const allowed =
            path === '/admin' ||
            path === '/admin/dashboard' ||
            path === '/admin/e-musrenbang' ||
            path.startsWith('/admin/e-musrenbang/');
        if (!allowed) {
            notify.error('Akses Ditolak (403)', 'Anda tidak memiliki hak akses ke halaman tersebut.');
            router.visit('/admin/dashboard', { replace: true });
            return;
        }
    }

    try {
        const saved = localStorage.getItem('bapperida_admin_sidebar');
        if (saved === 'hidden') {
            isSidebarOpen.value = false;
        }
    } catch {
        // ignore storage errors
    }

    // Auto-expand any group matching the active URL
    for (const group of navGroups) {
        if (group.children.some((c) => isRouteActive(c.href))) {
            openGroups.value[group.id] = true;
        }
    }

    document.addEventListener('click', handleDocumentClick);
    document.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
    document.removeEventListener('click', handleDocumentClick);
    document.removeEventListener('keydown', handleKeydown);
});
</script>

<template>
    <Head>
        <meta name="robots" content="noindex, nofollow" />
    </Head>

    <div class="min-h-screen bg-[#F8FAFC] text-slate-800 flex font-sans">
        <!-- DESKTOP SIDEBAR (Show/Hide Animated) -->
        <aside
            :class="[
                isSidebarOpen ? 'lg:w-72 lg:translate-x-0' : 'lg:w-0 lg:-translate-x-full',
                'hidden lg:flex lg:flex-col fixed inset-y-0 left-0 z-30 bg-[#024425] text-emerald-50 border-r border-emerald-950/60 transition-all duration-300 ease-in-out overflow-hidden',
            ]"
        >
            <div class="w-72 flex flex-col h-full">
                <!-- Sidebar Brand Header -->
                <div class="h-16 flex items-center gap-3 px-5 border-b border-white/10 shrink-0">
                    <img
                        src="/images/logo_pringsewu.png"
                        alt="Logo Kabupaten Pringsewu"
                        class="w-8 h-10 object-contain shrink-0"
                    />
                    <div class="min-w-0 leading-tight">
                        <span class="block text-sm font-extrabold text-white tracking-tight truncate">
                            BAPPERIDA
                        </span>
                        <span class="block text-[10px] font-semibold text-emerald-300 uppercase tracking-wider truncate">
                            Panel Administrator
                        </span>
                    </div>
                </div>

                <!-- Sidebar Scrollable Treeview Navigation -->
                <nav class="flex-1 overflow-y-auto px-3 py-4 space-y-1.5" aria-label="Menu Administrator">
                    <!-- Main Dashboard Link -->
                    <Link
                        href="/admin/dashboard"
                        :class="[
                            isRouteActive('/admin/dashboard')
                                ? 'bg-[#006c3a] text-white font-bold shadow-xs'
                                : 'text-emerald-100/85 hover:bg-white/10 hover:text-white font-medium',
                            'flex items-center gap-3 px-3 py-2.5 rounded-md text-xs transition-colors',
                        ]"
                    >
                        <LayoutDashboard class="w-4 h-4 shrink-0 text-emerald-300" />
                        <span>Dashboard</span>
                    </Link>

                    <div class="pt-2 pb-1 px-3">
                        <span class="text-[10px] font-bold uppercase tracking-[0.14em] text-emerald-300/65">
                            Kelola Portal
                        </span>
                    </div>

                    <!-- Treeview Groups -->
                    <div v-for="group in visibleNavGroups" :key="group.id" class="space-y-0.5">
                        <button
                            type="button"
                            class="w-full flex items-center justify-between px-3 py-2.5 rounded-md text-xs font-semibold text-emerald-50/90 hover:bg-white/10 hover:text-white transition-colors cursor-pointer"
                            @click="toggleGroup(group.id)"
                        >
                            <span class="flex items-center gap-2.5 min-w-0">
                                <component :is="group.icon" class="w-4 h-4 shrink-0 text-emerald-300/90" />
                                <span class="truncate">{{ group.label }}</span>
                            </span>
                            <ChevronDown
                                :class="[
                                    openGroups[group.id] ? 'rotate-180 text-emerald-300' : 'text-emerald-300/60',
                                    'w-3.5 h-3.5 shrink-0 transition-transform duration-200',
                                ]"
                            />
                        </button>

                        <!-- Treeview Children with Vertical Guide Line -->
                        <div
                            v-show="openGroups[group.id]"
                            class="ml-5 pl-3 border-l border-white/15 space-y-0.5 py-1"
                        >
                            <template v-for="child in group.children" :key="child.name">
                                <Link
                                    v-if="child.href !== '#'"
                                    :href="child.href"
                                    :class="[
                                        isRouteActive(child.href)
                                            ? 'bg-[#006c3a] text-white font-semibold'
                                            : 'text-emerald-100/75 hover:text-white hover:bg-white/8 font-medium',
                                        'flex items-center justify-between gap-2 px-2.5 py-2 rounded-sm text-xs transition-colors',
                                    ]"
                                >
                                    <span class="flex items-center gap-2 min-w-0">
                                        <component :is="child.icon" class="w-3.5 h-3.5 shrink-0 opacity-80" />
                                        <span class="truncate">{{ child.name }}</span>
                                    </span>
                                    <span
                                        v-if="child.badge"
                                        class="text-[9px] font-bold px-1.5 py-0.5 rounded-xs bg-emerald-400/20 text-emerald-200 shrink-0"
                                    >
                                        {{ child.badge }}
                                    </span>
                                </Link>

                                <button
                                    v-else
                                    type="button"
                                    class="w-full flex items-center justify-between gap-2 px-2.5 py-2 rounded-sm text-xs font-medium text-emerald-100/75 hover:text-white hover:bg-white/8 transition-colors cursor-pointer text-left"
                                    @click="handlePlaceholderClick(child.name)"
                                >
                                    <span class="flex items-center gap-2 min-w-0">
                                        <component :is="child.icon" class="w-3.5 h-3.5 shrink-0 opacity-75" />
                                        <span class="truncate">{{ child.name }}</span>
                                    </span>
                                    <span
                                        v-if="child.badge"
                                        class="text-[9px] font-bold px-1.5 py-0.5 rounded-xs bg-emerald-400/20 text-emerald-200 shrink-0"
                                    >
                                        {{ child.badge }}
                                    </span>
                                </button>
                            </template>
                        </div>
                    </div>
                </nav>

                <!-- Bottom Public Portal Shortcut -->
                <div class="p-3 border-t border-white/10 shrink-0">
                    <a
                        href="/"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="flex items-center justify-between px-3 py-2 rounded-md text-xs font-semibold text-emerald-100 hover:text-white bg-white/8 hover:bg-white/15 border border-white/10 transition-colors"
                    >
                        <span>Lihat Portal Publik</span>
                        <ExternalLink class="w-3.5 h-3.5 text-emerald-300" />
                    </a>
                </div>
            </div>
        </aside>

        <!-- MOBILE SIDEBAR BACKDROP & DRAWER -->
        <Transition
            enter-active-class="transition-opacity duration-200"
            enter-from-class="opacity-0"
            enter-to-class="opacity-100"
            leave-active-class="transition-opacity duration-150"
            leave-from-class="opacity-100"
            leave-to-class="opacity-0"
        >
            <div
                v-if="isMobileSidebarOpen"
                class="fixed inset-0 bg-slate-900/50 backdrop-blur-[1px] z-40 lg:hidden"
                @click="isMobileSidebarOpen = false"
            />
        </Transition>

        <aside
            :class="[
                isMobileSidebarOpen ? 'translate-x-0' : '-translate-x-full',
                'fixed inset-y-0 left-0 w-72 z-50 bg-[#024425] text-emerald-50 flex flex-col transition-transform duration-300 ease-out lg:hidden shadow-2xl',
            ]"
        >
            <div class="h-16 flex items-center justify-between px-5 border-b border-white/10">
                <div class="flex items-center gap-3">
                    <img
                        src="/images/logo_pringsewu.png"
                        alt="Logo Kabupaten Pringsewu"
                        class="w-8 h-10 object-contain"
                    />
                    <div class="leading-tight">
                        <span class="block text-sm font-extrabold text-white">BAPPERIDA</span>
                        <span class="block text-[10px] font-semibold text-emerald-300 uppercase">Panel Admin</span>
                    </div>
                </div>
                <button
                    type="button"
                    aria-label="Tutup menu"
                    class="p-1.5 rounded-sm text-emerald-200 hover:text-white hover:bg-white/10 cursor-pointer"
                    @click="isMobileSidebarOpen = false"
                >
                    <X class="w-5 h-5" />
                </button>
            </div>

            <nav class="flex-1 overflow-y-auto px-3 py-4 space-y-1.5">
                <Link
                    href="/admin/dashboard"
                    :class="[
                        isRouteActive('/admin/dashboard')
                            ? 'bg-[#006c3a] text-white font-bold'
                            : 'text-emerald-100/85 hover:bg-white/10 hover:text-white font-medium',
                        'flex items-center gap-3 px-3 py-2.5 rounded-md text-xs transition-colors',
                    ]"
                    @click="isMobileSidebarOpen = false"
                >
                    <LayoutDashboard class="w-4 h-4 shrink-0 text-emerald-300" />
                    <span>Dashboard</span>
                </Link>

                <div v-for="group in navGroups" :key="`mobile-${group.id}`" class="space-y-0.5">
                    <button
                        type="button"
                        class="w-full flex items-center justify-between px-3 py-2.5 rounded-md text-xs font-semibold text-emerald-50/90 hover:bg-white/10 transition-colors cursor-pointer"
                        @click="toggleGroup(group.id)"
                    >
                        <span class="flex items-center gap-2.5">
                            <component :is="group.icon" class="w-4 h-4 shrink-0 text-emerald-300" />
                            <span>{{ group.label }}</span>
                        </span>
                        <ChevronDown
                            :class="[
                                openGroups[group.id] ? 'rotate-180 text-emerald-300' : 'text-emerald-300/60',
                                'w-3.5 h-3.5 transition-transform duration-200',
                            ]"
                        />
                    </button>

                    <div
                        v-show="openGroups[group.id]"
                        class="ml-5 pl-3 border-l border-white/15 space-y-0.5 py-1"
                    >
                        <template v-for="child in group.children" :key="`mobile-child-${child.name}`">
                            <Link
                                v-if="child.href !== '#'"
                                :href="child.href"
                                :class="[
                                    isRouteActive(child.href)
                                        ? 'bg-[#006c3a] text-white font-semibold'
                                        : 'text-emerald-100/80 hover:text-white hover:bg-white/8 font-medium',
                                    'flex items-center gap-2 px-2.5 py-2 rounded-sm text-xs transition-colors',
                                ]"
                                @click="isMobileSidebarOpen = false"
                            >
                                <component :is="child.icon" class="w-3.5 h-3.5 shrink-0 opacity-80" />
                                <span>{{ child.name }}</span>
                            </Link>
                            <button
                                v-else
                                type="button"
                                class="w-full flex items-center gap-2 px-2.5 py-2 rounded-sm text-xs font-medium text-emerald-100/80 hover:text-white hover:bg-white/8 text-left cursor-pointer"
                                @click="handlePlaceholderClick(child.name)"
                            >
                                <component :is="child.icon" class="w-3.5 h-3.5 shrink-0 opacity-80" />
                                <span>{{ child.name }}</span>
                            </button>
                        </template>
                    </div>
                </div>
            </nav>
        </aside>

        <!-- MAIN WORKSPACE COLUMN -->
        <div
            :class="[
                isSidebarOpen ? 'lg:pl-72' : 'lg:pl-0',
                'flex-1 flex flex-col min-h-screen min-w-0 transition-all duration-300 ease-in-out',
            ]"
        >
            <!-- TOPBAR HEADER -->
            <header class="sticky top-0 z-20 h-16 bg-white border-b border-slate-200/90 px-4 sm:px-6 flex items-center justify-between gap-4">
                <!-- Left: Animated Show/Hide Sidebar Button -->
                <div class="flex items-center gap-3 min-w-0">
                    <button
                        type="button"
                        :aria-label="isSidebarOpen ? 'Sembunyikan menu sidebar' : 'Tampilkan menu sidebar'"
                        :title="isSidebarOpen ? 'Sembunyikan Sidebar' : 'Tampilkan Sidebar'"
                        class="group w-10 h-10 rounded-md border border-slate-200 bg-slate-50 hover:bg-emerald-50 hover:border-[#006c3a]/40 flex flex-col items-center justify-center gap-[5px] transition-all duration-200 cursor-pointer shrink-0"
                        @click="toggleSidebar"
                    >
                        <span
                            :class="[
                                isSidebarOpen ? 'w-4 -translate-x-0.5' : 'w-5 translate-x-0',
                                'block h-[2px] rounded-full bg-[#024425] group-hover:bg-[#006c3a] transition-all duration-300',
                            ]"
                        />
                        <span
                            class="block w-5 h-[2px] rounded-full bg-[#024425] group-hover:bg-[#006c3a] transition-all duration-300"
                        />
                        <span
                            :class="[
                                isSidebarOpen ? 'w-3 -translate-x-1' : 'w-5 translate-x-0',
                                'block h-[2px] rounded-full bg-[#006c3a] transition-all duration-300',
                            ]"
                        />
                    </button>

                    <div class="hidden sm:block min-w-0">
                        <h1 class="text-sm font-bold text-slate-900 truncate">
                            {{ title || 'Dashboard' }}
                        </h1>
                        <p class="text-[11px] text-slate-500 truncate">
                            BAPPERIDA Kabupaten Pringsewu
                        </p>
                    </div>
                </div>

                <!-- Right: Circle Profile Icon + Submenu Dropdown -->
                <div ref="profileMenuRef" class="relative shrink-0">
                    <button
                        type="button"
                        aria-haspopup="menu"
                        :aria-expanded="isProfileMenuOpen"
                        aria-label="Menu Profil Administrator"
                        class="relative inline-flex items-center gap-2.5 p-1 rounded-full hover:bg-slate-100 transition-colors cursor-pointer focus:outline-none focus:ring-2 focus:ring-[#006c3a]/30"
                        @click="isProfileMenuOpen = !isProfileMenuOpen"
                    >
                        <span class="hidden md:flex flex-col text-right pr-1 leading-tight">
                            <span class="text-xs font-bold text-slate-800 max-w-[160px] truncate">
                                {{ authUser?.name || 'Administrator' }}
                            </span>
                            <span class="text-[10px] font-semibold text-[#006c3a] uppercase tracking-wide">
                                {{ authUser?.role === 'super_admin' ? 'Super Admin' : (authUser?.role || 'Admin') }}
                            </span>
                        </span>

                        <!-- Circle Profile Avatar -->
                        <span class="relative w-10 h-10 rounded-full bg-[#024425] hover:bg-[#006c3a] text-white font-extrabold text-xs flex items-center justify-center ring-2 ring-emerald-700/20 transition-colors shadow-xs">
                            {{ userInitials }}
                            <span class="absolute bottom-0 right-0 w-2.5 h-2.5 rounded-full bg-emerald-400 ring-2 ring-white" />
                        </span>
                    </button>

                    <!-- Profile Dropdown Menu -->
                    <Transition
                        enter-active-class="transition duration-150 ease-out"
                        enter-from-class="opacity-0 translate-y-1.5 scale-95"
                        enter-to-class="opacity-100 translate-y-0 scale-100"
                        leave-active-class="transition duration-100 ease-in"
                        leave-from-class="opacity-100 translate-y-0 scale-100"
                        leave-to-class="opacity-0 translate-y-1.5 scale-95"
                    >
                        <div
                            v-if="isProfileMenuOpen"
                            role="menu"
                            class="absolute right-0 mt-2 w-60 bg-white rounded-md shadow-xl border border-slate-200 py-1.5 z-50"
                        >
                            <!-- User Header -->
                            <div class="px-4 py-2.5 border-b border-slate-100">
                                <p class="text-xs font-bold text-slate-900 truncate">
                                    {{ authUser?.name || 'Administrator' }}
                                </p>
                                <p class="text-[11px] text-slate-500 truncate mt-0.5">
                                    {{ authUser?.email || 'admin@bapperida.pringsewukab.go.id' }}
                                </p>
                            </div>

                            <!-- Menu Items -->
                            <div class="py-1">
                                <button
                                    type="button"
                                    role="menuitem"
                                    class="w-full flex items-center gap-2.5 px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-emerald-50 hover:text-[#024425] transition-colors cursor-pointer text-left"
                                    @click="handleProfileAction('Profil Administrator')"
                                >
                                    <User class="w-4 h-4 text-[#006c3a]" />
                                    <span>Profil</span>
                                </button>

                                <button
                                    type="button"
                                    role="menuitem"
                                    class="w-full flex items-center gap-2.5 px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-emerald-50 hover:text-[#024425] transition-colors cursor-pointer text-left"
                                    @click="handleProfileAction('Pengaturan Akun')"
                                >
                                    <Settings class="w-4 h-4 text-[#006c3a]" />
                                    <span>Pengaturan Akun</span>
                                </button>
                            </div>

                            <div class="border-t border-slate-100 pt-1">
                                <button
                                    type="button"
                                    role="menuitem"
                                    class="w-full flex items-center gap-2.5 px-4 py-2 text-xs font-bold text-rose-700 hover:bg-rose-50 transition-colors cursor-pointer text-left"
                                    @click="handleLogout"
                                >
                                    <LogOut class="w-4 h-4" />
                                    <span>Logout</span>
                                </button>
                            </div>
                        </div>
                    </Transition>
                </div>
            </header>

            <!-- CONTENT AREA WITH CONSISTENT BREADCRUMB -->
            <main class="flex-1 px-4 sm:px-6 lg:px-8 py-6">
                <div class="max-w-7xl mx-auto space-y-6">
                    <!-- Consistent Breadcrumb Bar -->
                    <nav
                        aria-label="Breadcrumb"
                        class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500 bg-white px-4 py-2.5 rounded-md border border-slate-200/80"
                    >
                        <Link
                            href="/admin/dashboard"
                            class="inline-flex items-center gap-1 text-slate-500 hover:text-[#024425] transition-colors"
                        >
                            <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        </Link>
                        <template v-for="(crumb, index) in resolvedBreadcrumbs" :key="`${crumb.label}-${index}`">
                            <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                            <Link
                                v-if="crumb.href && index < resolvedBreadcrumbs.length - 1"
                                :href="crumb.href"
                                class="font-medium text-slate-600 hover:text-[#024425] transition-colors"
                            >
                                {{ crumb.label }}
                            </Link>
                            <span
                                v-else
                                class="font-bold text-[#024425]"
                                aria-current="page"
                            >
                                {{ crumb.label }}
                            </span>
                        </template>
                    </nav>

                    <!-- Page Slot -->
                    <slot />
                </div>
            </main>

            <!-- ADMIN FOOTER WITH OFFICIAL CREDIT -->
            <footer class="bg-white border-t border-slate-200/80 px-4 sm:px-6 lg:px-8 py-4 mt-auto">
                <div class="max-w-7xl mx-auto flex flex-col sm:flex-row items-center justify-between gap-2 text-xs text-slate-500">
                    <span>© {{ new Date().getFullYear() }} BAPPERIDA Kabupaten Pringsewu</span>
                    <span class="font-bold text-[#024425]">
                        Development By BAPPERIDA Kab. Pringsewu
                    </span>
                </div>
            </footer>
        </div>
    </div>
</template>

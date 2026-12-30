<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import {
    Users,
    Activity,
    FileText,
    Newspaper,
    Clock,
    ExternalLink,
    ArrowRight,
    ClipboardCheck,
    Inbox,
    ShieldCheck,
    Search,
    Layers,
    BarChart3,
    MessageSquareHeart,
    MessageSquare,
    UserCog,
    ShieldAlert,
} from 'lucide-vue-next';

interface ActivityLogItem {
    id: string;
    action: string;
    description: string;
    actor_name?: string;
    actor_role?: string;
    ip_address?: string | null;
    created_at: string;
}

interface Props {
    currentUser: {
        id: string;
        name: string;
        email: string;
        role: string;
        last_login_at?: string | null;
        last_login_ip?: string | null;
    };
    stats: {
        total_users: number;
        total_logs: number;
        total_documents: number;
        total_news: number;
        total_employees: number;
        total_ikm: number;
        total_searches: number;
        pending_comments: number;
        total_musrenbang: number;
        musrenbang_pending: number;
        musrenbang_open: boolean;
        musrenbang_year: number;
        total_sppg: number;
        sppg_pending_kabupaten: number;
        sppg_published: number;
        total_tickets: number;
        tickets_open: number;
        security_alerts_recent: number;
    };
    recentLogs: ActivityLogItem[];
}

defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Dashboard' },
];

const currentWib = ref('');
let timer: ReturnType<typeof setInterval> | null = null;

const updateWibClock = () => {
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

    const months = [
        'Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni',
        'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember',
    ];
    const get = (t: string) => parts.find((p) => p.type === t)?.value ?? '00';
    const day = Number(get('day'));
    const month = months[Math.max(0, Math.min(11, Number(get('month')) - 1))];
    currentWib.value = `${day} ${month} ${get('year')} | ${get('hour')}.${get('minute')}.${get('second')} WIB`;
};

const formatLogTime = (iso: string): string => {
    try {
        const d = new Date(iso);
        return (
            new Intl.DateTimeFormat('id-ID', {
                timeZone: 'Asia/Jakarta',
                day: '2-digit',
                month: 'short',
                year: 'numeric',
                hour: '2-digit',
                minute: '2-digit',
            }).format(d) + ' WIB'
        );
    } catch {
        return iso;
    }
};

const actionBadgeClass = (action: string): string => {
    if (action.includes('failed') || action.includes('locked') || action.includes('bot') || action.includes('forbidden')) {
        return 'bg-rose-50 text-rose-700 border-rose-200';
    }
    if (action.includes('login')) {
        return 'bg-emerald-50 text-[#024425] border-emerald-200';
    }
    if (action.includes('deleted') || action.includes('export')) {
        return 'bg-amber-50 text-amber-800 border-amber-200';
    }
    return 'bg-slate-100 text-slate-700 border-slate-200';
};

const quickActions = [
    {
        name: 'Berita 6 Bidang',
        desc: 'Tulis, sunting & publikasikan rilis berita serta info berjalan.',
        icon: Newspaper,
        href: '/admin/berita',
    },
    {
        name: 'Dokumen Daerah',
        desc: 'Unggah RPJPD, RPJMD, RKPD, kajian, analisis & laporan indeks.',
        icon: FileText,
        href: '/admin/dokumen',
    },
    {
        name: 'E-Musrenbang RKPD',
        desc: 'Verifikasi usulan kecamatan/pekon & atur jadwal pengajuan.',
        icon: ClipboardCheck,
        href: '/admin/e-musrenbang',
    },
    {
        name: 'Audit SPPG (MBG)',
        desc: 'Pantau peta dapur MBG & sahkan hasil verifikasi kecamatan.',
        icon: ShieldCheck,
        href: '/admin/audit-sppg',
    },
    {
        name: 'Ticket Komunikasi',
        desc: 'Balas laporan & koordinasi lintas role kecamatan, pekon & SPPG.',
        icon: Inbox,
        href: '/admin/ticket',
    },
    {
        name: 'Data Pokok Pegawai',
        desc: 'Kelola identitas pegawai terintegrasi ke Pejabat & SOTK.',
        icon: BarChart3,
        href: '/admin/profil/statistik-pegawai',
    },
    {
        name: 'Tema Header Event',
        desc: 'Atur desain header hari besar & jadwal pergantian otomatis WIB.',
        icon: Layers,
        href: '/admin/beranda/header',
    },
    {
        name: 'Manajemen Pengguna',
        desc: 'Kelola akun operator, reset sandi & export distribusi Excel.',
        icon: UserCog,
        href: '/admin/pengguna',
    },
    {
        name: 'Pengaturan SEO',
        desc: 'Kelola meta tag Google, Open Graph, JSON-LD & sitemap XML.',
        icon: Search,
        href: '/admin/seo',
    },
    {
        name: 'Audit Trail ISO',
        desc: 'Analisa log keamanan lengkap & unduh laporan audit Excel.',
        icon: Activity,
        href: '/admin/audit-trail',
    },
];

onMounted(() => {
    updateWibClock();
    timer = setInterval(updateWibClock, 1000);
});

onUnmounted(() => {
    if (timer) clearInterval(timer);
});
</script>

<template>
    <Head title="Dashboard - Panel Administrator BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Dashboard" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Greeting Banner -->
            <section class="rounded-lg bg-[#024425] text-white p-6 sm:p-7 border border-emerald-950/60 shadow-xs">
                <div class="flex flex-col md:flex-row md:items-center justify-between gap-5">
                    <div class="space-y-1.5">
                        <div class="inline-flex items-center gap-2 text-xs font-semibold text-emerald-300">
                            <Clock class="w-3.5 h-3.5" />
                            <span class="tabular-nums">{{ currentWib || 'Memuat waktu WIB...' }}</span>
                        </div>
                        <h2 class="text-xl sm:text-2xl font-extrabold tracking-tight text-white">
                            Selamat Datang, {{ currentUser.name }}
                        </h2>
                        <p class="text-xs sm:text-sm text-emerald-100/85 max-w-2xl leading-relaxed">
                            Pusat kendali portal resmi BAPPERIDA Kabupaten Pringsewu — pantau publikasi, layanan perencanaan berjenjang, audit SPPG MBG, dan keamanan sistem secara real-time.
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2.5 shrink-0">
                        <Link
                            href="/admin/berita"
                            class="inline-flex items-center gap-2 px-4 py-2.5 rounded-md text-xs font-bold text-white bg-[#006c3a] hover:bg-emerald-700 border border-emerald-500/40 transition-colors"
                        >
                            <Newspaper class="w-3.5 h-3.5" />
                            <span>Kelola Berita</span>
                        </Link>
                        <a
                            href="/"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="inline-flex items-center gap-2 px-4 py-2.5 rounded-md text-xs font-bold text-[#024425] bg-white hover:bg-emerald-50 transition-colors shadow-xs"
                        >
                            <span>Buka Portal Publik</span>
                            <ExternalLink class="w-3.5 h-3.5" />
                        </a>
                    </div>
                </div>
            </section>

            <!-- Baris 1: 4 Kartu Metrik Utama Konten & Layanan -->
            <section class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                <Link
                    href="/admin/berita"
                    class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/50 transition-colors block"
                >
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Berita 6 Bidang</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <Newspaper class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">{{ stats.total_news }}</p>
                    <p class="mt-1 text-[11px] text-slate-500">Artikel terpublikasi</p>
                </Link>

                <Link
                    href="/admin/dokumen"
                    class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/50 transition-colors block"
                >
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Dokumen Publik</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <FileText class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">{{ stats.total_documents }}</p>
                    <p class="mt-1 text-[11px] text-slate-500">Perencanaan, Kajian &amp; Indeks</p>
                </Link>

                <Link
                    href="/admin/e-musrenbang"
                    class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/50 transition-colors block"
                >
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Usulan E-Musrenbang</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <ClipboardCheck class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">{{ stats.total_musrenbang }}</p>
                    <p class="mt-1 text-[11px] font-semibold" :class="stats.musrenbang_open ? 'text-[#006c3a]' : 'text-slate-500'">
                        RKPD {{ stats.musrenbang_year }} • {{ stats.musrenbang_open ? 'Dibuka' : 'Ditutup' }}
                    </p>
                </Link>

                <Link
                    href="/admin/audit-sppg"
                    class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/50 transition-colors block"
                >
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Dapur SPPG (MBG)</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <ShieldCheck class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">{{ stats.total_sppg }}</p>
                    <p class="mt-1 text-[11px] text-slate-500">{{ stats.sppg_published }} terbit publik</p>
                </Link>
            </section>

            <!-- Baris 2: Widget Operasional & Antrean Tindak Lanjut Super Admin -->
            <section class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                <Link
                    href="/admin/e-musrenbang"
                    class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs hover:border-amber-300 transition-colors flex items-center justify-between gap-3"
                >
                    <div>
                        <span class="text-[11px] font-bold uppercase tracking-wider text-slate-400">Antrean E-Musrenbang</span>
                        <div class="text-lg font-extrabold text-slate-900 mt-0.5 tabular-nums">
                            {{ stats.musrenbang_pending }} <span class="text-xs font-medium text-slate-500">menunggu</span>
                        </div>
                    </div>
                    <span class="px-2.5 py-1 rounded-xs bg-amber-50 text-amber-800 border border-amber-200 text-[10px] font-bold shrink-0">
                        Tinjau
                    </span>
                </Link>

                <Link
                    href="/admin/audit-sppg"
                    class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs hover:border-emerald-300 transition-colors flex items-center justify-between gap-3"
                >
                    <div>
                        <span class="text-[11px] font-bold uppercase tracking-wider text-slate-400">Pengesahan SPPG</span>
                        <div class="text-lg font-extrabold text-slate-900 mt-0.5 tabular-nums">
                            {{ stats.sppg_pending_kabupaten }} <span class="text-xs font-medium text-slate-500">siap sahkan</span>
                        </div>
                    </div>
                    <span class="px-2.5 py-1 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[10px] font-bold shrink-0">
                        Verifikasi
                    </span>
                </Link>

                <Link
                    href="/admin/ticket"
                    class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs hover:border-sky-300 transition-colors flex items-center justify-between gap-3"
                >
                    <div>
                        <span class="text-[11px] font-bold uppercase tracking-wider text-slate-400">Ticket Komunikasi</span>
                        <div class="text-lg font-extrabold text-slate-900 mt-0.5 tabular-nums">
                            {{ stats.tickets_open }} <span class="text-xs font-medium text-slate-500">aktif / {{ stats.total_tickets }}</span>
                        </div>
                    </div>
                    <span class="px-2.5 py-1 rounded-xs bg-sky-50 text-sky-800 border border-sky-200 text-[10px] font-bold shrink-0">
                        Buka
                    </span>
                </Link>

                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs flex items-center justify-between gap-3">
                    <div>
                        <span class="text-[11px] font-bold uppercase tracking-wider text-slate-400">SDM &amp; Pengguna</span>
                        <div class="text-lg font-extrabold text-slate-900 mt-0.5 tabular-nums">
                            {{ stats.total_users }} <span class="text-xs font-medium text-slate-500">akun • {{ stats.total_employees }} pegawai</span>
                        </div>
                    </div>
                    <Link
                        href="/admin/pengguna"
                        class="px-2.5 py-1 rounded-xs bg-slate-100 hover:bg-[#024425] text-slate-700 hover:text-white text-[10px] font-bold shrink-0 transition-colors"
                    >
                        Kelola
                    </Link>
                </div>
            </section>

            <!-- Baris 3: Aksi Cepat Populer (Kiri) & Aktivitas Terbaru Scrollable (Kanan) -->
            <section class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Kiri: Aksi Cepat Pengelolaan Harian -->
                <div class="lg:col-span-7 space-y-5">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between">
                            <div>
                                <h3 class="text-sm font-bold text-[#024425]">
                                    Aksi Cepat Pengelolaan Portal
                                </h3>
                                <p class="text-xs text-slate-500 mt-0.5">
                                    Pintasan modul yang paling sering digunakan untuk operasional harian BAPPERIDA
                                </p>
                            </div>
                        </div>

                        <div class="p-4 grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <Link
                                v-for="act in quickActions"
                                :key="act.name"
                                :href="act.href"
                                class="p-3.5 rounded-md border border-slate-200/80 hover:border-[#006c3a]/60 hover:bg-emerald-50/35 transition-all flex items-start justify-between gap-3 group"
                            >
                                <div class="flex items-start gap-3 min-w-0">
                                    <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] group-hover:bg-[#024425] group-hover:text-white flex items-center justify-center shrink-0 transition-colors">
                                        <component :is="act.icon" class="w-4 h-4" />
                                    </span>
                                    <div class="min-w-0">
                                        <div class="text-xs font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors">
                                            {{ act.name }}
                                        </div>
                                        <p class="text-[11px] text-slate-500 mt-0.5 leading-snug line-clamp-2">
                                            {{ act.desc }}
                                        </p>
                                    </div>
                                </div>
                                <ArrowRight class="w-3.5 h-3.5 text-slate-400 group-hover:text-[#006c3a] group-hover:translate-x-0.5 transition-all shrink-0 mt-1" />
                            </Link>
                        </div>

                        <div class="px-5 py-3 border-t border-slate-100 bg-slate-50/70 text-[11px] text-slate-500">
                            Untuk mengakses modul dan pengaturan lainnya secara lengkap, silakan gunakan <strong class="text-[#024425]">menu sidebar</strong> di sebelah kiri.
                        </div>
                    </div>

                    <!-- Widget Ringkasan Interaksi Publik -->
                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                        <Link
                            href="/admin/ikm"
                            class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs hover:border-[#006c3a]/50 transition-colors flex items-center gap-3"
                        >
                            <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center shrink-0">
                                <MessageSquareHeart class="w-4 h-4" />
                            </span>
                            <div>
                                <div class="text-lg font-extrabold text-slate-900 tabular-nums">{{ stats.total_ikm }}</div>
                                <div class="text-[11px] text-slate-500 font-medium">Responden IKM</div>
                            </div>
                        </Link>

                        <Link
                            href="/admin/audit-pencarian"
                            class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs hover:border-[#006c3a]/50 transition-colors flex items-center gap-3"
                        >
                            <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center shrink-0">
                                <Search class="w-4 h-4" />
                            </span>
                            <div>
                                <div class="text-lg font-extrabold text-slate-900 tabular-nums">{{ stats.total_searches }}</div>
                                <div class="text-[11px] text-slate-500 font-medium">Log Pencarian Publik</div>
                            </div>
                        </Link>

                        <Link
                            href="/admin/komentar"
                            class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs hover:border-[#006c3a]/50 transition-colors flex items-center gap-3"
                        >
                            <span class="w-9 h-9 rounded-sm bg-amber-50 text-amber-700 flex items-center justify-center shrink-0">
                                <MessageSquare class="w-4 h-4" />
                            </span>
                            <div>
                                <div class="text-lg font-extrabold text-slate-900 tabular-nums">{{ stats.pending_comments }}</div>
                                <div class="text-[11px] text-slate-500 font-medium">Komentar Menunggu</div>
                            </div>
                        </Link>
                    </div>
                </div>

                <!-- Kanan: Aktivitas Terbaru (Scrollable + Lihat Selengkapnya ke /admin/audit-trail) -->
                <div class="lg:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col">
                    <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between gap-2">
                        <div>
                            <h3 class="text-sm font-bold text-[#024425]">
                                Aktivitas Terbaru
                            </h3>
                            <p class="text-xs text-slate-500 mt-0.5">
                                Riwayat sesi &amp; perubahan sistem ({{ stats.total_logs.toLocaleString('id-ID') }} total)
                            </p>
                        </div>
                        <Link
                            href="/admin/audit-trail"
                            class="inline-flex items-center gap-1 text-[11px] font-bold text-[#006c3a] hover:text-[#024425] hover:underline shrink-0"
                        >
                            <span>Lihat Selengkapnya</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>

                    <div
                        v-if="stats.security_alerts_recent > 0"
                        class="px-5 py-2.5 bg-rose-50/80 border-b border-rose-200/70 flex items-center justify-between gap-2 text-[11px] text-rose-800"
                    >
                        <span class="inline-flex items-center gap-1.5 font-bold">
                            <ShieldAlert class="w-3.5 h-3.5 shrink-0" />
                            {{ stats.security_alerts_recent }} peringatan keamanan pada log terbaru
                        </span>
                        <Link href="/admin/audit-trail?category=security" class="font-extrabold underline">
                            Periksa
                        </Link>
                    </div>

                    <!-- Scrollable Feed -->
                    <div class="max-h-[430px] overflow-y-auto divide-y divide-slate-100">
                        <div
                            v-for="log in recentLogs"
                            :key="log.id"
                            class="px-5 py-3.5 space-y-1 hover:bg-slate-50/70 transition-colors"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <span
                                    :class="actionBadgeClass(log.action)"
                                    class="inline-flex items-center px-2 py-0.5 rounded-xs border text-[10px] font-bold font-mono"
                                >
                                    {{ log.action }}
                                </span>
                                <span class="text-[10px] text-slate-400 tabular-nums shrink-0">
                                    {{ formatLogTime(log.created_at) }}
                                </span>
                            </div>
                            <p class="text-xs text-slate-700 leading-snug">
                                {{ log.description }}
                            </p>
                            <p class="text-[10px] text-slate-400 flex items-center justify-between gap-2">
                                <span class="font-semibold text-slate-500">{{ log.actor_name || 'Sistem' }}</span>
                                <span v-if="log.ip_address" class="font-mono">IP: {{ log.ip_address }}</span>
                            </p>
                        </div>

                        <div v-if="recentLogs.length === 0" class="px-5 py-10 text-center text-xs text-slate-400">
                            Belum ada aktivitas tercatat.
                        </div>
                    </div>

                    <div class="px-5 py-3 border-t border-slate-100 bg-slate-50/70 flex items-center justify-between">
                        <span class="text-[11px] text-slate-500">Menampilkan {{ recentLogs.length }} log terbaru</span>
                        <Link
                            href="/admin/audit-trail"
                            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold transition-colors"
                        >
                            <span>Lihat Selengkapnya &amp; Export</span>
                            <ArrowRight class="w-3 h-3" />
                        </Link>
                    </div>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

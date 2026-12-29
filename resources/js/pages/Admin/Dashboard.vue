<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    Users,
    Activity,
    FileText,
    Newspaper,
    Clock,
    Globe,
    Megaphone,
    Image as ImageIcon,
    LayoutGrid,
    ExternalLink,
    CheckCircle2,
    ArrowRight,
} from 'lucide-vue-next';

interface ActivityLogItem {
    id: string;
    action: string;
    description: string;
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
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'short',
            year: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
        }).format(d) + ' WIB';
    } catch {
        return iso;
    }
};

const actionBadgeClass = (action: string): string => {
    if (action.includes('failed') || action.includes('locked') || action.includes('bot')) {
        return 'bg-rose-50 text-rose-700 border-rose-200';
    }
    if (action.includes('login')) {
        return 'bg-emerald-50 text-[#024425] border-emerald-200';
    }
    return 'bg-slate-100 text-slate-700 border-slate-200';
};

const contentModules = [
    {
        name: 'Topbar & Sosial Media',
        desc: 'Pengaturan tautan TikTok, Instagram, Facebook, YouTube, dan info kontak resmi.',
        icon: Globe,
        stage: 'Aktif',
        href: '/admin/beranda/topbar',
    },
    {
        name: 'Teks Berjalan (Running Text)',
        desc: 'Kelola pengumuman prioritas yang tampil berjalan di bawah header navigasi.',
        icon: Megaphone,
        stage: 'Aktif',
        href: '/admin/beranda/teks-berjalan',
    },
    {
        name: 'Hero Slider Beranda',
        desc: 'Unggah dan atur slide banner utama, judul, serta lokasi ikonik Pringsewu.',
        icon: ImageIcon,
        stage: 'Aktif',
        href: '/admin/beranda/hero-slider',
    },
    {
        name: 'Menu Shortcut (16 Ikon)',
        desc: 'Konfigurasi 16 tautan cepat layanan & aplikasi strategis di bawah hero slider.',
        icon: LayoutGrid,
        stage: 'Aktif',
        href: '/admin/beranda/shortcut',
    },
];

const openModuleNotice = (name: string) => {
    notify.info(name, 'Siap dikembangkan pada tahap pengelolaan konten dinamis berikutnya.');
};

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
                            Kelola seluruh konten portal resmi BAPPERIDA Kabupaten Pringsewu secara terpusat, terstruktur, dan siap indeks mesin pencari.
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2.5 shrink-0">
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

            <!-- Summary Metric Cards -->
            <section class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                <div class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/40 transition-colors">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Administrator Aktif</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <Users class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">
                        {{ stats.total_users }}
                    </p>
                    <p class="mt-1 text-[11px] text-slate-500">
                        Akun pengelola terdaftar
                    </p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/40 transition-colors">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Dokumen Publik</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <FileText class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">
                        {{ stats.total_documents }}
                    </p>
                    <p class="mt-1 text-[11px] text-slate-500">
                        Perencanaan, Kajian & Analisis
                    </p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/40 transition-colors">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Berita 6 Bidang</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <Newspaper class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">
                        {{ stats.total_news }}
                    </p>
                    <p class="mt-1 text-[11px] text-slate-500">
                        Artikel & rilis terpublikasi
                    </p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs hover:border-[#006c3a]/40 transition-colors">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Catatan Aktivitas</span>
                        <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <Activity class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-3 text-2xl font-extrabold text-slate-900 tabular-nums">
                        {{ stats.total_logs }}
                    </p>
                    <p class="mt-1 text-[11px] text-slate-500">
                        Tercatat di database MariaDB
                    </p>
                </div>
            </section>

            <!-- Main Two-Column Grid -->
            <section class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                <!-- Left: Dynamic Content Modules Queue -->
                <div class="lg:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between">
                        <div>
                            <h3 class="text-sm font-bold text-[#024425]">
                                Modul Pengelolaan Konten Beranda
                            </h3>
                            <p class="text-xs text-slate-500 mt-0.5">
                                Susunan modul dinamis dari bagian atas website hingga ke bawah
                            </p>
                        </div>
                        <span class="inline-flex items-center gap-1 px-2.5 py-1 rounded-sm bg-emerald-50 text-[#006c3a] text-[11px] font-bold">
                            <CheckCircle2 class="w-3.5 h-3.5" />
                            <span>Siap Dikembangkan</span>
                        </span>
                    </div>

                    <div class="divide-y divide-slate-100">
                        <template v-for="mod in contentModules" :key="mod.name">
                            <Link
                                v-if="mod.href !== '#'"
                                :href="mod.href"
                                class="w-full px-5 py-4 flex items-center justify-between gap-4 hover:bg-emerald-50/40 transition-colors text-left group"
                            >
                                <div class="flex items-start gap-3.5 min-w-0">
                                    <span class="w-9 h-9 rounded-sm bg-[#024425] text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                        <component :is="mod.icon" class="w-4 h-4" />
                                    </span>
                                    <div class="min-w-0">
                                        <div class="flex items-center gap-2">
                                            <span class="text-xs sm:text-sm font-bold text-[#024425]">
                                                {{ mod.name }}
                                            </span>
                                            <span class="text-[10px] font-bold px-2 py-0.5 rounded-xs bg-emerald-100 text-[#024425]">
                                                {{ mod.stage }}
                                            </span>
                                        </div>
                                        <p class="text-xs text-slate-500 mt-0.5 leading-relaxed">
                                            {{ mod.desc }}
                                        </p>
                                    </div>
                                </div>
                                <ArrowRight class="w-4 h-4 text-[#006c3a] group-hover:translate-x-0.5 transition-all shrink-0" />
                            </Link>
                            <button
                                v-else
                                type="button"
                                class="w-full px-5 py-4 flex items-center justify-between gap-4 hover:bg-slate-50 transition-colors text-left cursor-pointer group"
                                @click="openModuleNotice(mod.name)"
                            >
                                <div class="flex items-start gap-3.5 min-w-0">
                                    <span class="w-9 h-9 rounded-sm bg-emerald-50 text-[#006c3a] group-hover:bg-[#024425] group-hover:text-white flex items-center justify-center shrink-0 transition-colors mt-0.5">
                                        <component :is="mod.icon" class="w-4 h-4" />
                                    </span>
                                    <div class="min-w-0">
                                        <div class="flex items-center gap-2">
                                            <span class="text-xs sm:text-sm font-bold text-slate-900 group-hover:text-[#024425] transition-colors">
                                                {{ mod.name }}
                                            </span>
                                            <span class="text-[10px] font-bold px-2 py-0.5 rounded-xs bg-slate-100 text-slate-600">
                                                {{ mod.stage }}
                                            </span>
                                        </div>
                                        <p class="text-xs text-slate-500 mt-0.5 leading-relaxed">
                                            {{ mod.desc }}
                                        </p>
                                    </div>
                                </div>
                                <ArrowRight class="w-4 h-4 text-slate-400 group-hover:text-[#006c3a] group-hover:translate-x-0.5 transition-all shrink-0" />
                            </button>
                        </template>
                    </div>
                </div>

                <!-- Right: Live Recent Activity Logs from MariaDB -->
                <div class="lg:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col">
                    <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between">
                        <div>
                            <h3 class="text-sm font-bold text-[#024425]">
                                Aktivitas Terbaru
                            </h3>
                            <p class="text-xs text-slate-500 mt-0.5">
                                Riwayat sesi & perubahan sistem
                            </p>
                        </div>
                        <span class="text-[11px] font-semibold text-slate-400">
                            {{ recentLogs.length }} terakhir
                        </span>
                    </div>

                    <div v-if="recentLogs.length === 0" class="p-8 text-center text-xs text-slate-500 my-auto">
                        Belum ada catatan aktivitas yang tersimpan.
                    </div>

                    <ul v-else class="divide-y divide-slate-100 flex-1">
                        <li
                            v-for="log in recentLogs"
                            :key="log.id"
                            class="px-5 py-3.5 space-y-1.5 hover:bg-slate-50/70 transition-colors"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <span
                                    :class="[
                                        actionBadgeClass(log.action),
                                        'inline-flex items-center px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                    ]"
                                >
                                    {{ log.action }}
                                </span>
                                <span class="text-[10px] text-slate-400 tabular-nums">
                                    {{ formatLogTime(log.created_at) }}
                                </span>
                            </div>
                            <p class="text-xs text-slate-700 leading-snug">
                                {{ log.description }}
                            </p>
                            <p v-if="log.ip_address" class="text-[10px] font-mono text-slate-400">
                                IP: {{ log.ip_address }}
                            </p>
                        </li>
                    </ul>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

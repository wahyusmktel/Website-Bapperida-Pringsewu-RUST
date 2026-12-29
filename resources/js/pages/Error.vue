<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Head, Link, usePage } from '@inertiajs/vue3';
import {
    ArrowLeft,
    Home,
    LayoutDashboard,
    FileText,
    Newspaper,
    Building2,
    Inbox,
    Compass,
} from 'lucide-vue-next';

interface ErrorProp {
    status?: number;
    message?: string;
}

interface Props {
    error?: ErrorProp;
    status?: number;
    message?: string;
}

const props = defineProps<Props>();
const page = usePage();
const isAuthenticated = computed(() => Boolean((page.props.auth as { user?: unknown })?.user));

const statusCode = computed<number>(() => props.error?.status ?? props.status ?? 404);
const currentPath = ref('');

onMounted(() => {
    currentPath.value = window.location.pathname + window.location.search;
});

const copy = computed(() => {
    switch (statusCode.value) {
        case 403:
            return {
                label: 'Akses Ditolak',
                title: 'Anda Tidak Memiliki Izin Akses',
                description:
                    'Halaman atau sumber daya yang Anda minta dibatasi hanya untuk pengguna berwenang di lingkungan BAPPERIDA Kabupaten Pringsewu.',
            };
        case 419:
            return {
                label: 'Sesi Kedaluwarsa',
                title: 'Sesi Halaman Telah Berakhir',
                description:
                    'Demi menjaga keamanan data, sesi formulir ini telah kedaluwarsa. Silakan muat ulang halaman lalu coba kembali.',
            };
        case 429:
            return {
                label: 'Batas Permintaan',
                title: 'Terlalu Banyak Permintaan',
                description:
                    'Sistem menerima terlalu banyak permintaan dalam waktu singkat. Mohon tunggu beberapa saat sebelum mencoba lagi.',
            };
        case 503:
            return {
                label: 'Pemeliharaan Sistem',
                title: 'Layanan Sedang Dalam Pemeliharaan',
                description:
                    'Portal BAPPERIDA Kabupaten Pringsewu sedang menjalani pemeliharaan berkala. Kami akan segera kembali beroperasi normal.',
            };
        case 500:
            return {
                label: 'Kendala Teknis',
                title: 'Terjadi Gangguan Pada Server',
                description:
                    'Maaf, sistem mengalami kendala internal saat memproses permintaan Anda. Silakan coba kembali beberapa saat lagi.',
            };
        default:
            return {
                label: 'Halaman Tidak Ditemukan',
                title: 'Tautan yang Anda Tuju Tidak Tersedia',
                description:
                    'Halaman mungkin telah dipindahkan, dihapus, atau terdapat karakter yang tidak valid pada alamat URL yang Anda ketikkan.',
            };
    }
});

const quickLinks = [
    { name: 'Beranda Utama', href: '/', icon: Home },
    { name: 'Profil Bapperida', href: '/profil/bapperida', icon: Building2 },
    { name: 'Dokumen Perencanaan', href: '/dokumen/perencanaan', icon: FileText },
    { name: 'Warta & Berita', href: '/berita', icon: Newspaper },
    { name: 'Layanan & Aspirasi', href: '/layanan', icon: Inbox },
];

const goBack = () => {
    if (window.history.length > 1) {
        window.history.back();
    } else {
        window.location.href = '/';
    }
};
</script>

<template>
    <Head :title="`${statusCode} - ${copy.label} | BAPPERIDA Kabupaten Pringsewu`" />

    <div class="min-h-screen flex flex-col bg-[#F8FAFC] text-slate-800 font-sans">
        <!-- Top Brand Strip -->
        <header class="bg-white border-b border-slate-200/80 px-6 sm:px-10 py-4">
            <div class="max-w-5xl mx-auto flex items-center justify-between">
                <Link href="/" class="inline-flex items-center gap-3 group">
                    <img
                        src="/images/logo_pringsewu.png"
                        alt="Logo Kabupaten Pringsewu"
                        class="w-8 h-10 object-contain shrink-0"
                    />
                    <div class="leading-tight">
                        <span class="block text-sm font-extrabold text-[#024425] tracking-tight group-hover:text-[#006c3a] transition-colors">
                            BAPPERIDA
                        </span>
                        <span class="block text-[10px] font-semibold text-[#006c3a] uppercase tracking-wider">
                            Kabupaten Pringsewu
                        </span>
                    </div>
                </Link>

                <Link
                    href="/"
                    class="inline-flex items-center gap-1.5 text-xs font-semibold text-slate-600 hover:text-[#024425] transition-colors"
                >
                    <Home class="w-3.5 h-3.5" />
                    <span>Portal Utama</span>
                </Link>
            </div>
        </header>

        <!-- Main Editorial 404 Section -->
        <main class="flex-1 flex items-center px-6 sm:px-10 py-14 sm:py-20">
            <div class="max-w-5xl mx-auto w-full grid grid-cols-1 lg:grid-cols-12 gap-10 lg:gap-12 items-center">
                <!-- Left Column: Status Code & Message -->
                <div class="lg:col-span-7 space-y-6">
                    <div class="space-y-3">
                        <div class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.18em] text-[#006c3a]">
                            <Compass class="w-4 h-4" />
                            <span>Kesalahan {{ statusCode }} • {{ copy.label }}</span>
                        </div>

                        <div class="flex items-baseline gap-4">
                            <span class="text-6xl sm:text-7xl font-extrabold tracking-tighter text-[#024425] leading-none">
                                {{ statusCode }}
                            </span>
                            <span class="h-1 w-14 bg-[#006c3a] rounded-xs mb-2" aria-hidden="true" />
                        </div>

                        <h1 class="text-2xl sm:text-3xl font-extrabold text-slate-900 tracking-tight leading-snug pt-1">
                            {{ copy.title }}
                        </h1>

                        <p class="text-sm sm:text-base text-slate-600 leading-relaxed max-w-xl">
                            {{ copy.description }}
                        </p>
                    </div>

                    <!-- Requested URL Display (Safe Text Interpolation) -->
                    <div
                        v-if="currentPath"
                        class="inline-flex items-center gap-2.5 px-3.5 py-2 rounded-md bg-white border border-slate-200 text-xs text-slate-500 max-w-full"
                    >
                        <span class="font-semibold text-slate-400 uppercase tracking-wider text-[10px] shrink-0">
                            URL
                        </span>
                        <span class="h-3.5 w-px bg-slate-200 shrink-0" aria-hidden="true" />
                        <code class="font-mono text-slate-700 truncate">
                            {{ currentPath }}
                        </code>
                    </div>

                    <!-- Action Buttons -->
                    <div class="flex flex-wrap items-center gap-3 pt-2">
                        <Link
                            v-if="statusCode === 403 && isAuthenticated"
                            href="/admin/dashboard"
                            class="nav-gloss inline-flex items-center gap-2 px-5 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] transition-colors shadow-xs"
                        >
                            <LayoutDashboard class="w-4 h-4" />
                            <span>Kembali ke Dashboard Saya</span>
                        </Link>
                        <Link
                            v-else
                            href="/"
                            class="nav-gloss inline-flex items-center gap-2 px-5 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] transition-colors shadow-xs"
                        >
                            <Home class="w-4 h-4" />
                            <span>Kembali ke Beranda</span>
                        </Link>

                        <button
                            type="button"
                            class="inline-flex items-center gap-2 px-5 py-2.5 rounded-md text-xs sm:text-sm font-semibold text-slate-700 bg-white hover:bg-slate-100 border border-slate-300 transition-colors cursor-pointer"
                            @click="goBack"
                        >
                            <ArrowLeft class="w-4 h-4" />
                            <span>Halaman Sebelumnya</span>
                        </button>
                    </div>
                </div>

                <!-- Right Column: Clean Quick Navigation Card -->
                <div class="lg:col-span-5">
                    <div class="bg-white rounded-lg border border-slate-200/90 shadow-xs p-6 space-y-4">
                        <div class="border-b border-slate-100 pb-3">
                            <h2 class="text-sm font-bold text-[#024425]">
                                Tautan Cepat Portal
                            </h2>
                            <p class="text-xs text-slate-500 mt-0.5">
                                Kunjungi halaman resmi BAPPERIDA Kabupaten Pringsewu berikut:
                            </p>
                        </div>

                        <nav class="space-y-1.5">
                            <Link
                                v-for="item in quickLinks"
                                :key="item.href"
                                :href="item.href"
                                class="flex items-center justify-between px-3 py-2.5 rounded-md text-xs font-semibold text-slate-700 hover:text-[#024425] hover:bg-emerald-50/70 border border-transparent hover:border-emerald-200/70 transition-all group"
                            >
                                <span class="flex items-center gap-2.5">
                                    <span class="w-7 h-7 rounded-sm bg-emerald-50 text-[#006c3a] group-hover:bg-[#006c3a] group-hover:text-white flex items-center justify-center transition-colors">
                                        <component :is="item.icon" class="w-3.5 h-3.5" />
                                    </span>
                                    <span>{{ item.name }}</span>
                                </span>
                                <span class="text-slate-400 group-hover:text-[#006c3a] group-hover:translate-x-0.5 transition-all">
                                    →
                                </span>
                            </Link>
                        </nav>
                    </div>
                </div>
            </div>
        </main>

        <!-- Clean Footer Credit -->
        <footer class="bg-white border-t border-slate-200/80 px-6 sm:px-10 py-4">
            <div class="max-w-5xl mx-auto flex flex-col sm:flex-row items-center justify-between gap-2 text-[11px] text-slate-500">
                <span>Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu</span>
                <span class="font-bold text-[#024425]">
                    Development By : BAPPERIDA Kab. Pringsewu
                </span>
            </div>
        </footer>
    </div>
</template>

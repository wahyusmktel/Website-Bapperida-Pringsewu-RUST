<script setup lang="ts">
import { computed } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import {
    ClipboardList,
    Send,
    CheckCircle2,
    Clock,
    CalendarClock,
    MapPin,
    ArrowRight,
    FileCheck2,
    Building2,
    ExternalLink,
    ShieldCheck,
    UserCog,
    MessageSquare,
} from 'lucide-vue-next';

interface CurrentUser {
    id: string;
    name: string;
    email: string;
    role: string;
    district_name?: string | null;
    village_name?: string | null;
    last_login_at?: string | null;
    last_login_ip?: string | null;
}

interface MusrenbangStats {
    total: number;
    menunggu: number;
    lolos_kecamatan: number;
    forum_opd: number;
    diakomodir: number;
    ditangguhkan: number;
    total_budget: number;
}

interface MusrenbangWindow {
    is_open: boolean;
    manual_enabled: boolean;
    planning_year: number;
    open_at: string | null;
    close_at: string | null;
}

interface ProposalSummary {
    id: string;
    ticket_code: string;
    planning_year: number;
    district_name: string;
    village_name: string;
    sector: string;
    title: string;
    estimated_budget: number;
    target_opd: string;
    status: string;
}

interface Props {
    currentUser: CurrentUser;
    musrenbangStats: MusrenbangStats;
    musrenbangWindow: MusrenbangWindow;
    recentProposals: ProposalSummary[];
}

const props = defineProps<Props>();

const isKecamatan = computed(() => props.currentUser.role === 'admin_kecamatan');
const isPekon = computed(() => props.currentUser.role === 'admin_pekon');

const scopeTitle = computed(() => {
    if (isKecamatan.value) {
        return `Kecamatan ${props.currentUser.district_name || '-'}`;
    }
    return `${props.currentUser.village_name || 'Pekon'}, Kec. ${props.currentUser.district_name || '-'}`;
});

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: isKecamatan.value ? 'Dashboard Kecamatan' : 'Dashboard Pekon / Kelurahan' },
];

const statusBadge = (st: string) => {
    switch (st) {
        case 'diakomodir':
            return { label: 'Diakomodir RKPD', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' };
        case 'forum_opd':
            return { label: 'Forum OPD', cls: 'bg-amber-50 text-amber-900 border-amber-200' };
        case 'verifikasi_kecamatan':
            return { label: 'Lolos Kecamatan', cls: 'bg-sky-50 text-sky-900 border-sky-200' };
        case 'ditangguhkan':
            return { label: 'Ditangguhkan', cls: 'bg-rose-50 text-rose-800 border-rose-200' };
        default:
            return { label: 'Menunggu Verifikasi', cls: 'bg-slate-100 text-slate-700 border-slate-200' };
    }
};

const formatRupiah = (val: number) =>
    new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(val);

const formatSchedule = (raw?: string | null) => {
    if (!raw) return '';
    return raw.replace('T', ' ') + ' WIB';
};
</script>

<template>
    <Head :title="`${isKecamatan ? 'Dashboard Kecamatan' : 'Dashboard Pekon'} - E-Musrenbang BAPPERIDA Pringsewu`" />

    <AdminLayout
        :title="isKecamatan ? 'Dashboard Admin Kecamatan' : 'Dashboard Admin Pekon / Kelurahan'"
        :breadcrumbs="breadcrumbs"
    >
        <div class="space-y-6">
            <!-- Welcome & RKPD Schedule Banner -->
            <section class="relative overflow-hidden rounded-lg bg-[#024425] text-white p-6 sm:p-7 shadow-sm">
                <img
                    src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                    alt=""
                    class="absolute inset-0 w-full h-full object-cover opacity-20 pointer-events-none"
                    aria-hidden="true"
                />
                <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/95 via-[#024425]/85 to-[#006c3a]/70 pointer-events-none" />

                <div class="relative z-10 flex flex-col lg:flex-row lg:items-center justify-between gap-5">
                    <div class="space-y-2 max-w-2xl">
                        <div class="flex flex-wrap items-center gap-2">
                            <span
                                :class="[
                                    musrenbangWindow.is_open
                                        ? 'bg-emerald-400/20 text-emerald-100 border-emerald-300/35'
                                        : 'bg-rose-500/25 text-rose-100 border-rose-300/35',
                                    'px-2.5 py-0.5 rounded-xs border text-[10px] font-extrabold uppercase tracking-wider',
                                ]"
                            >
                                {{
                                    musrenbangWindow.is_open
                                        ? `Pengajuan RKPD ${musrenbangWindow.planning_year} DIBUKA`
                                        : `Pengajuan RKPD ${musrenbangWindow.planning_year} DITUTUP`
                                }}
                            </span>
                            <span class="inline-flex items-center gap-1 text-[11px] font-semibold text-emerald-200">
                                <MapPin class="w-3.5 h-3.5" />
                                {{ scopeTitle }}
                            </span>
                        </div>

                        <h2 class="text-xl sm:text-2xl font-extrabold tracking-tight leading-snug">
                            Selamat Datang, {{ currentUser.name }}
                        </h2>

                        <p class="text-xs sm:text-sm text-emerald-100/90 leading-relaxed">
                            <template v-if="isKecamatan">
                                Panel kerja resmi <strong>Operator Kecamatan {{ currentUser.district_name }}</strong> untuk mengelola verifikasi E-Musrenbang RKPD, monitoring &amp; audit lapangan SPPG (MBG), serta akun operator Pekon.
                            </template>
                            <template v-else>
                                Panel kerja resmi <strong>Musrenbang Tingkat Pekon / Kelurahan</strong> untuk menginput usulan prioritas warga {{ currentUser.village_name }} beserta berkas PDF dan dokumentasi lapangan.
                            </template>
                        </p>

                        <p
                            v-if="musrenbangWindow.open_at || musrenbangWindow.close_at"
                            class="inline-flex items-center gap-1.5 text-[11px] text-emerald-200/90 pt-0.5"
                        >
                            <CalendarClock class="w-3.5 h-3.5" />
                            <span>
                                Jadwal Pengajuan:
                                {{ musrenbangWindow.open_at ? formatSchedule(musrenbangWindow.open_at) : 'Sekarang' }}
                                –
                                {{ musrenbangWindow.close_at ? formatSchedule(musrenbangWindow.close_at) : 'Hingga Ditutup' }}
                            </span>
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2.5 shrink-0">
                        <Link
                            v-if="musrenbangWindow.is_open"
                            href="/admin/e-musrenbang?tab=ajukan"
                            class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-white text-[#024425] hover:bg-emerald-50 text-xs font-extrabold shadow-xs transition-colors"
                        >
                            <Send class="w-3.5 h-3.5" />
                            <span>Ajukan Usulan Baru</span>
                        </Link>
                        <Link
                            href="/admin/e-musrenbang"
                            class="inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-white/15 hover:bg-white/25 border border-white/25 text-white text-xs font-bold transition-colors"
                        >
                            <ClipboardList class="w-3.5 h-3.5" />
                            <span>{{ isKecamatan ? 'Review Usulan Kecamatan' : 'Kelola Daftar Usulan' }}</span>
                        </Link>
                    </div>
                </div>
            </section>

            <!-- Aksi Cepat Kecamatan (Shortcut ke E-Musrenbang RKPD, Audit SPPG MBG, Pengguna & Ticket) -->
            <section v-if="isKecamatan" class="space-y-2.5">
                <div class="flex items-center justify-between">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Aksi Cepat
                    </h3>
                    <span class="text-[11px] text-slate-400">Akses cepat modul layanan Kecamatan {{ currentUser.district_name }}</span>
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5">
                <Link
                    href="/admin/e-musrenbang"
                    class="group bg-white rounded-xl border border-slate-200 hover:border-[#006c3a] p-4 shadow-2xs hover:shadow-md transition-all flex items-start gap-3.5"
                >
                    <div class="w-10 h-10 rounded-lg bg-emerald-50 group-hover:bg-[#024425] text-[#024425] group-hover:text-white flex items-center justify-center shrink-0 transition-colors">
                        <ClipboardList class="w-5 h-5" />
                    </div>
                    <div class="min-w-0 flex-1">
                        <h3 class="text-xs font-extrabold text-slate-900 group-hover:text-[#024425] flex items-center justify-between gap-1">
                            <span>E-Musrenbang RKPD</span>
                            <ArrowRight class="w-3.5 h-3.5 opacity-60 group-hover:translate-x-0.5 transition-transform" />
                        </h3>
                        <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                            Daftar, review &amp; verifikasi usulan Pekon Kecamatan {{ currentUser.district_name }}.
                        </p>
                    </div>
                </Link>

                <Link
                    href="/admin/audit-sppg"
                    class="group bg-white rounded-xl border border-emerald-200 hover:border-[#024425] p-4 shadow-2xs hover:shadow-md transition-all flex items-start gap-3.5"
                >
                    <div class="w-10 h-10 rounded-lg bg-[#024425] text-white flex items-center justify-center shrink-0">
                        <ShieldCheck class="w-5 h-5 text-emerald-300" />
                    </div>
                    <div class="min-w-0 flex-1">
                        <h3 class="text-xs font-extrabold text-[#024425] flex items-center justify-between gap-1">
                            <span>Audit SPPG (MBG)</span>
                            <ArrowRight class="w-3.5 h-3.5 opacity-70 group-hover:translate-x-0.5 transition-transform" />
                        </h3>
                        <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                            Monitoring self-asesmen &amp; audit langsung dapur SPPG MBG.
                        </p>
                    </div>
                </Link>

                <Link
                    href="/admin/pengguna"
                    class="group bg-white rounded-xl border border-slate-200 hover:border-[#006c3a] p-4 shadow-2xs hover:shadow-md transition-all flex items-start gap-3.5"
                >
                    <div class="w-10 h-10 rounded-lg bg-sky-50 group-hover:bg-sky-700 text-sky-700 group-hover:text-white flex items-center justify-center shrink-0 transition-colors">
                        <UserCog class="w-5 h-5" />
                    </div>
                    <div class="min-w-0 flex-1">
                        <h3 class="text-xs font-extrabold text-slate-900 group-hover:text-sky-800 flex items-center justify-between gap-1">
                            <span>Manajemen Pengguna</span>
                            <ArrowRight class="w-3.5 h-3.5 opacity-60 group-hover:translate-x-0.5 transition-transform" />
                        </h3>
                        <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                            Generate akun Pekon, export Excel &amp; reset sandi SPPG.
                        </p>
                    </div>
                </Link>

                <Link
                    href="/admin/ticket"
                    class="group bg-white rounded-xl border border-slate-200 hover:border-[#006c3a] p-4 shadow-2xs hover:shadow-md transition-all flex items-start gap-3.5"
                >
                    <div class="w-10 h-10 rounded-lg bg-amber-50 group-hover:bg-amber-600 text-amber-700 group-hover:text-white flex items-center justify-center shrink-0 transition-colors">
                        <MessageSquare class="w-5 h-5" />
                    </div>
                    <div class="min-w-0 flex-1">
                        <h3 class="text-xs font-extrabold text-slate-900 group-hover:text-amber-800 flex items-center justify-between gap-1">
                            <span>Ticket Komunikasi</span>
                            <ArrowRight class="w-3.5 h-3.5 opacity-60 group-hover:translate-x-0.5 transition-transform" />
                        </h3>
                        <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                            Koordinasi lintas role dengan Pekon, SPPG &amp; Kabupaten.
                        </p>
                    </div>
                </Link>
                </div>
            </section>

            <!-- Role-Scoped KPI Cards -->
            <section class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#024425]">
                    <div class="flex items-center justify-between">
                        <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                            {{ isKecamatan ? 'Total Usulan Kecamatan' : 'Total Usulan Pekon' }}
                        </span>
                        <ClipboardList class="w-4 h-4 text-[#024425]" />
                    </div>
                    <p class="text-2xl font-extrabold text-[#024425] tabular-nums mt-2">
                        {{ musrenbangStats.total }}
                    </p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Usulan tercatat di wilayah Anda</p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-amber-500">
                    <div class="flex items-center justify-between">
                        <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                            {{ isKecamatan ? 'Perlu Review Kecamatan' : 'Menunggu Verifikasi' }}
                        </span>
                        <Clock class="w-4 h-4 text-amber-600" />
                    </div>
                    <p class="text-2xl font-extrabold text-amber-700 tabular-nums mt-2">
                        {{ musrenbangStats.menunggu }}
                    </p>
                    <p class="text-[11px] text-slate-500 mt-0.5">
                        {{ isKecamatan ? 'Menunggu tindak lanjut Anda' : 'Menunggu review kecamatan' }}
                    </p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#006c3a]">
                    <div class="flex items-center justify-between">
                        <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                            Lolos &amp; Diakomodir
                        </span>
                        <CheckCircle2 class="w-4 h-4 text-[#006c3a]" />
                    </div>
                    <p class="text-2xl font-extrabold text-[#006c3a] tabular-nums mt-2">
                        {{ musrenbangStats.lolos_kecamatan + musrenbangStats.forum_opd + musrenbangStats.diakomodir }}
                    </p>
                    <p class="text-[11px] text-slate-500 mt-0.5">
                        {{ musrenbangStats.diakomodir }} diakomodir RKPD
                    </p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-sky-600">
                    <div class="flex items-center justify-between">
                        <span class="text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                            Total Estimasi Pagu
                        </span>
                        <Building2 class="w-4 h-4 text-sky-700" />
                    </div>
                    <p class="text-base sm:text-lg font-extrabold text-slate-900 tabular-nums mt-2 truncate">
                        {{ formatRupiah(musrenbangStats.total_budget) }}
                    </p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Akumulasi usulan wilayah</p>
                </div>
            </section>

            <!-- Recent Proposals & Quick Guide -->
            <section class="grid grid-cols-1 lg:grid-cols-12 gap-5">
                <div class="lg:col-span-8 bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex items-center justify-between gap-2">
                        <div>
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Usulan Terbaru Wilayah {{ isKecamatan ? `Kec. ${currentUser.district_name}` : currentUser.village_name }}
                            </h3>
                        </div>
                        <Link
                            href="/admin/e-musrenbang"
                            class="inline-flex items-center gap-1 text-xs font-bold text-[#006c3a] hover:text-[#024425]"
                        >
                            <span>Lihat Semua</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>

                    <ul v-if="recentProposals.length > 0" class="divide-y divide-slate-100">
                        <li
                            v-for="p in recentProposals"
                            :key="p.id"
                            class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-2 hover:bg-slate-50/70"
                        >
                            <div class="min-w-0 space-y-1">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-mono font-bold">
                                        {{ p.ticket_code }}
                                    </span>
                                    <span
                                        class="px-2 py-0.5 rounded-xs border text-[10px] font-bold"
                                        :class="statusBadge(p.status).cls"
                                    >
                                        {{ statusBadge(p.status).label }}
                                    </span>
                                    <span class="text-[11px] text-slate-500">{{ p.village_name }}</span>
                                </div>
                                <p class="text-xs font-extrabold text-slate-900 truncate">{{ p.title }}</p>
                            </div>
                            <div class="text-left sm:text-right shrink-0">
                                <span class="text-xs font-extrabold text-[#024425] tabular-nums">
                                    {{ formatRupiah(p.estimated_budget) }}
                                </span>
                                <span class="block text-[10px] text-slate-400">{{ p.sector }}</span>
                            </div>
                        </li>
                    </ul>
                    <div v-else class="p-8 text-center text-xs text-slate-500">
                        Belum ada usulan E-Musrenbang di wilayah Anda. Klik <strong>Ajukan Usulan Baru</strong> untuk memulai.
                    </div>
                </div>

                <!-- Panduan Tugas Peran -->
                <div class="lg:col-span-4 space-y-4">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-3">
                        <div class="flex items-center gap-2 text-[#024425]">
                            <FileCheck2 class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-xs font-extrabold uppercase tracking-wider">
                                {{ isKecamatan ? 'Tugas Admin Kecamatan' : 'Tugas Admin Pekon / Kelurahan' }}
                            </h3>
                        </div>

                        <ol class="space-y-2 text-xs text-slate-600 list-decimal pl-4 leading-relaxed">
                            <template v-if="isKecamatan">
                                <li>Tinjau detail berkas PDF usulan &amp; foto eksisting dari seluruh pekon di Kecamatan {{ currentUser.district_name }}.</li>
                                <li>Lakukan <strong>Review Kecamatan</strong> untuk meloloskan usulan prioritas ke Forum OPD atau menangguhkan usulan yang belum lengkap.</li>
                                <li>Ajukan usulan strategis lintas pekon tingkat kecamatan selama periode RKPD dibuka.</li>
                            </template>
                            <template v-else>
                                <li>Siapkan berkas <strong>Proposal Usulan (PDF)</strong> dan <strong>Foto Kondisi Eksisting Lokasi</strong>.</li>
                                <li>Tandai titik koordinat lokasi secara akurat melalui <strong>Peta Satelit</strong>.</li>
                                <li>Pantau perkembangan status tiket usulan hingga tahap verifikasi kecamatan &amp; RKPD.</li>
                            </template>
                        </ol>

                        <div class="pt-2 border-t border-slate-100">
                            <a
                                href="/e-musrenbang"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="inline-flex items-center gap-1.5 text-xs font-bold text-[#006c3a] hover:text-[#024425]"
                            >
                                <span>Lihat Portal Publik E-Musrenbang</span>
                                <ExternalLink class="w-3.5 h-3.5" />
                            </a>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

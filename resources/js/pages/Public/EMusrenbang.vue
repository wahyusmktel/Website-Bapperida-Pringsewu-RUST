<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link, usePage } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    LogIn,
    Search,
    Building2,
    MapPin,
    BarChart3,
    Ticket,
    X,
    CalendarClock,
    FileText,
    Download,
} from 'lucide-vue-next';

interface MusrenbangItem {
    id: string;
    ticket_code: string;
    planning_year: number;
    stage_level: string;
    district_name: string;
    village_name: string;
    sector: string;
    title: string;
    location_detail: string;
    volume_unit: string;
    estimated_budget: number;
    description: string;
    proposer_name: string;
    proposer_role: string;
    photo_path: string | null;
    proposal_pdf_path?: string | null;
    latitude?: number | null;
    longitude?: number | null;
    target_opd: string;
    status: string;
    verifier_notes: string | null;
    created_at: string;
}

interface GisDistrictItem {
    id: string;
    name: string;
}

interface MusrenbangWindow {
    is_open: boolean;
    manual_enabled: boolean;
    planning_year: number;
    open_at: string | null;
    close_at: string | null;
}

interface Props {
    proposals: MusrenbangItem[];
    districts: GisDistrictItem[];
    musrenbangWindow: MusrenbangWindow;
}

const props = defineProps<Props>();
const page = usePage();
const isLoggedIn = computed(() => Boolean((page.props.auth as { user?: unknown })?.user));

const submitHref = computed(() =>
    isLoggedIn.value ? '/admin/e-musrenbang?tab=ajukan' : '/admin/login'
);

type ActiveTab = 'ringkasan' | 'daftar';
const activeTab = ref<ActiveTab>('ringkasan');

const searchQuery = ref('');
const districtFilter = ref('all');
const sectorFilter = ref('all');
const statusFilter = ref('all');
const selectedProposal = ref<MusrenbangItem | null>(null);

const sectors = [
    'Infrastruktur & Jalan',
    'Pertanian & Irigasi',
    'Air Bersih & Sanitasi',
    'Pendidikan',
    'Kesehatan & Stunting',
    'UMKM & Ekonomi',
    'Lingkungan & Kebencanaan',
];

const statusMeta: Record<string, { label: string; cls: string }> = {
    diajukan: { label: 'Menunggu Verifikasi', cls: 'bg-slate-100 text-slate-700 border-slate-200' },
    verifikasi_kecamatan: { label: 'Lolos Musrenbang Kec.', cls: 'bg-sky-50 text-sky-900 border-sky-200' },
    forum_opd: { label: 'Pembahasan Forum OPD', cls: 'bg-amber-50 text-amber-900 border-amber-200' },
    diakomodir: { label: 'Diakomodir RKPD', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' },
    ditangguhkan: { label: 'Ditangguhkan', cls: 'bg-rose-50 text-rose-800 border-rose-200' },
};

const cycleSteps = [
    { num: '01', title: 'Musrenbang Pekon / Kel', desc: 'Operator Pekon menginput usulan prioritas warga di 131 pekon & kelurahan.' },
    { num: '02', title: 'Musrenbang Kecamatan', desc: 'Admin Kecamatan memverifikasi kewilayahan & skala prioritas 9 kecamatan.' },
    { num: '03', title: 'Forum Perangkat Daerah', desc: 'Sinkronisasi teknis, survei lapangan & penyesuaian kamus usulan OPD.' },
    { num: '04', title: 'Musrenbang Kabupaten', desc: 'Kesepakatan rancangan RKPD Kabupaten Pringsewu bersama pemangku kepentingan.' },
    { num: '05', title: 'Penetapan RKPD & SIPD', desc: 'Integrasi usulan terakomodir ke dalam RKPD & SIPD-RI Kemendagri.' },
];

const stats = computed(() => {
    const all = props.proposals;
    return {
        total: all.length,
        diakomodir: all.filter((p) => p.status === 'diakomodir').length,
        diproses: all.filter((p) => p.status === 'verifikasi_kecamatan' || p.status === 'forum_opd').length,
        totalBudget: all.reduce((acc, p) => acc + (p.estimated_budget || 0), 0),
    };
});

const byDistrict = computed(() =>
    props.districts.map((d) => ({
        name: d.name,
        count: props.proposals.filter((p) => p.district_name.toLowerCase() === d.name.toLowerCase()).length,
    }))
);

const filteredProposals = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.proposals.filter((p) => {
        const mDist = districtFilter.value === 'all' || p.district_name === districtFilter.value;
        const mSec = sectorFilter.value === 'all' || p.sector === sectorFilter.value;
        const mStat = statusFilter.value === 'all' || p.status === statusFilter.value;
        const mQ =
            !q ||
            p.ticket_code.toLowerCase().includes(q) ||
            p.title.toLowerCase().includes(q) ||
            p.village_name.toLowerCase().includes(q) ||
            p.district_name.toLowerCase().includes(q) ||
            p.target_opd.toLowerCase().includes(q);
        return mDist && mSec && mStat && mQ;
    });
});

const formatRupiah = (val: number) =>
    new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(val);

const formatScheduleDate = (raw?: string | null) => {
    if (!raw) return '';
    return raw.replace('T', ' ') + ' WIB';
};
</script>

<template>
    <Head>
        <title>E-Musrenbang RKPD - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Sistem E-Musrenbang Kabupaten Pringsewu: transparansi siklus Musrenbang RKPD, pelacakan nomor tiket usulan pekon/kecamatan, dan portal login pengajuan berjenjang."
        />
    </Head>

    <PublicLayout title="E-Musrenbang RKPD">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">E-Musrenbang RKPD</span>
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
                        <span class="text-xs font-bold uppercase tracking-[0.14em] text-[#006c3a]">
                            Perencanaan Berjenjang • Periode Pengajuan RKPD {{ musrenbangWindow.planning_year }} {{ musrenbangWindow.is_open ? 'Dibuka' : 'Ditutup' }}
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        E-Musrenbang Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Portal transparansi Musyawarah Perencanaan Pembangunan Daerah Kabupaten Pringsewu. Pengajuan usulan dilakukan secara berjenjang oleh <strong>Admin Pekon/Kelurahan</strong> dan direview oleh <strong>Admin Kecamatan</strong> hingga <strong>BAPPERIDA</strong>.
                    </p>
                    <p
                        v-if="musrenbangWindow.open_at || musrenbangWindow.close_at"
                        class="inline-flex items-center gap-1.5 text-[11px] font-semibold text-slate-500"
                    >
                        <CalendarClock class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>
                            Jadwal Pengajuan:
                            {{ musrenbangWindow.open_at ? formatScheduleDate(musrenbangWindow.open_at) : 'Mulai Sekarang' }}
                            –
                            {{ musrenbangWindow.close_at ? formatScheduleDate(musrenbangWindow.close_at) : 'Sampai Ditutup' }}
                        </span>
                    </p>
                </div>

                <!-- Tombol Masuk Dan Kelola Usulan -->
                <div class="shrink-0">
                    <Link
                        :href="submitHref"
                        class="nav-gloss inline-flex items-center gap-2 px-5 py-3 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs sm:text-sm font-bold shadow-sm transition-colors"
                    >
                        <LogIn class="w-4 h-4" />
                        <span>Masuk Dan Kelola Usulan</span>
                    </Link>
                </div>
            </div>
        </section>

        <!-- Main Section (2 Tab Publik: Ringkasan & Lacak Tiket) -->
        <section class="max-w-7xl mx-auto px-4 sm:px-8 py-8 sm:py-10 space-y-6">
            <div class="flex items-center gap-2 border-b border-slate-200 overflow-x-auto">
                <button
                    type="button"
                    :class="[
                        activeTab === 'ringkasan'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'ringkasan'"
                >
                    <BarChart3 class="w-4 h-4" />
                    <span>Ringkasan &amp; Tahapan Siklus</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'daftar'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'daftar'"
                >
                    <Ticket class="w-4 h-4" />
                    <span>Daftar &amp; Lacak Tiket Usulan ({{ proposals.length }})</span>
                </button>
            </div>

            <!-- TAB 1: RINGKASAN & TAHAPAN SIKLUS -->
            <div v-if="activeTab === 'ringkasan'" class="space-y-6">
                <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#024425]">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Total Usulan Masuk</span>
                        <span class="block text-2xl font-extrabold text-[#024425] tabular-nums mt-1">{{ stats.total }} Usulan</span>
                    </div>
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#006c3a]">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Diakomodir RKPD</span>
                        <span class="block text-2xl font-extrabold text-[#006c3a] tabular-nums mt-1">{{ stats.diakomodir }} Usulan</span>
                    </div>
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#0369a1]">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Verifikasi &amp; Forum OPD</span>
                        <span class="block text-2xl font-extrabold text-[#0369a1] tabular-nums mt-1">{{ stats.diproses }} Usulan</span>
                    </div>
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-amber-600">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Total Estimasi Pagu</span>
                        <span class="block text-base sm:text-lg font-extrabold text-slate-900 tabular-nums mt-1">
                            {{ formatRupiah(stats.totalBudget) }}
                        </span>
                    </div>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                    <div>
                        <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                            Alur Perencanaan Pembangunan Daerah
                        </span>
                        <h2 class="text-base sm:text-lg font-extrabold text-[#024425]">
                            5 Tahapan Siklus E-Musrenbang RKPD Kabupaten Pringsewu
                        </h2>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3">
                        <div
                            v-for="st in cycleSteps"
                            :key="st.num"
                            class="rounded-sm border border-slate-200/90 bg-slate-50/60 p-4 space-y-1.5 border-t-2 border-t-[#024425]"
                        >
                            <span class="inline-block px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold">
                                Tahap {{ st.num }}
                            </span>
                            <h3 class="text-xs font-extrabold text-slate-900">{{ st.title }}</h3>
                            <p class="text-[11px] text-slate-600 leading-relaxed">{{ st.desc }}</p>
                        </div>
                    </div>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                    <div>
                        <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                            Sebaran Usulan E-Musrenbang di 9 Kecamatan
                        </h3>
                        <p class="text-xs text-slate-500">Klik kecamatan untuk langsung melihat daftar usulan &amp; status verifikasinya.</p>
                    </div>
                    <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-2.5">
                        <button
                            v-for="d in byDistrict"
                            :key="d.name"
                            type="button"
                            class="text-left rounded-sm border border-slate-200 bg-slate-50/60 hover:bg-emerald-50 hover:border-emerald-300 px-3.5 py-2.5 transition-colors cursor-pointer"
                            @click="
                                districtFilter = d.name;
                                activeTab = 'daftar';
                            "
                        >
                            <span class="block text-[11px] font-bold text-slate-700 truncate">Kec. {{ d.name }}</span>
                            <span class="block text-base font-extrabold text-[#024425] tabular-nums">{{ d.count }} Usulan</span>
                        </button>
                    </div>
                </div>
            </div>

            <!-- TAB 2: DAFTAR & PELACAKAN NOMOR TIKET USULAN -->
            <div v-else class="space-y-4">
                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-12 gap-3">
                    <div class="lg:col-span-4 relative">
                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari Nomor Tiket (MSRB-2027-...) atau judul..."
                            class="w-full pl-8 pr-3 py-2 rounded-sm border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="lg:col-span-3">
                        <select v-model="districtFilter" class="w-full px-3 py-2 rounded-sm border border-slate-200 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="all">Semua 9 Kecamatan</option>
                            <option v-for="d in districts" :key="d.id" :value="d.name">Kecamatan {{ d.name }}</option>
                        </select>
                    </div>
                    <div class="lg:col-span-3">
                        <select v-model="sectorFilter" class="w-full px-3 py-2 rounded-sm border border-slate-200 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="all">Semua Bidang Urusan</option>
                            <option v-for="s in sectors" :key="s" :value="s">{{ s }}</option>
                        </select>
                    </div>
                    <div class="lg:col-span-2">
                        <select v-model="statusFilter" class="w-full px-3 py-2 rounded-sm border border-slate-200 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="all">Semua Status</option>
                            <option value="diajukan">Menunggu Verifikasi</option>
                            <option value="verifikasi_kecamatan">Lolos Kecamatan</option>
                            <option value="forum_opd">Forum OPD</option>
                            <option value="diakomodir">Diakomodir RKPD</option>
                            <option value="ditangguhkan">Ditangguhkan</option>
                        </select>
                    </div>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul v-if="filteredProposals.length > 0" class="divide-y divide-slate-100">
                        <li
                            v-for="p in filteredProposals"
                            :key="p.id"
                            class="p-4 sm:px-5 hover:bg-emerald-50/30 transition-colors cursor-pointer flex flex-col lg:flex-row lg:items-center justify-between gap-3"
                            @click="selectedProposal = p"
                        >
                            <div class="space-y-1.5 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-mono font-bold">{{ p.ticket_code }}</span>
                                    <span class="px-2 py-0.5 rounded-xs border text-[10px] font-bold" :class="statusMeta[p.status]?.cls">
                                        {{ statusMeta[p.status]?.label || p.status }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">{{ p.sector }}</span>
                                    <span class="text-[11px] font-semibold text-slate-500 inline-flex items-center gap-1">
                                        <MapPin class="w-3 h-3 text-[#006c3a]" />
                                        {{ p.village_name ? `${p.village_name}, ` : '' }}Kec. {{ p.district_name }}
                                    </span>
                                </div>
                                <h3 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ p.title }}</h3>
                                <p class="text-[11px] text-slate-600 line-clamp-1">
                                    OPD Tujuan: <strong>{{ p.target_opd }}</strong>
                                    <span v-if="p.volume_unit"> • Volume: {{ p.volume_unit }}</span>
                                </p>
                            </div>
                            <div class="shrink-0 text-left lg:text-right">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Estimasi Pagu RKPD {{ p.planning_year }}</span>
                                <span class="text-sm font-extrabold text-[#024425] tabular-nums">{{ formatRupiah(p.estimated_budget) }}</span>
                            </div>
                        </li>
                    </ul>
                    <div v-else class="p-8 text-center text-xs text-slate-500">
                        Tidak ditemukan usulan yang sesuai dengan filter atau nomor tiket tersebut.
                    </div>
                </div>
            </div>
        </section>

        <!-- MODAL DETAIL USULAN -->
        <Teleport to="body">
            <div
                v-if="selectedProposal"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="selectedProposal = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-2xl overflow-hidden flex flex-col max-h-[90vh]">
                    <div class="relative px-6 py-5 bg-[#024425] text-white overflow-hidden">
                        <img src="/images/backgrounds/modal_header_tapis_gajah.jpg" alt="" class="absolute inset-0 w-full h-full object-cover object-center opacity-30 pointer-events-none" aria-hidden="true" />
                        <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/90 via-[#024425]/70 to-[#024425]/40 pointer-events-none" aria-hidden="true" />
                        <div class="relative z-10 flex items-start justify-between gap-4">
                            <div class="space-y-1">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/20 text-[10px] font-mono font-extrabold">
                                    {{ selectedProposal.ticket_code }} • RKPD {{ selectedProposal.planning_year }}
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold leading-snug">{{ selectedProposal.title }}</h3>
                            </div>
                            <button type="button" class="p-1.5 rounded-sm bg-black/30 hover:bg-black/50 text-white cursor-pointer shrink-0" @click="selectedProposal = null">
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-6 overflow-y-auto space-y-4">
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="px-2.5 py-1 rounded-xs border text-xs font-extrabold" :class="statusMeta[selectedProposal.status]?.cls">
                                Status: {{ statusMeta[selectedProposal.status]?.label || selectedProposal.status }}
                            </span>
                            <span class="px-2.5 py-1 rounded-xs bg-slate-100 text-slate-700 text-xs font-bold">{{ selectedProposal.sector }}</span>
                        </div>
                        <img v-if="selectedProposal.photo_path" :src="selectedProposal.photo_path" :alt="selectedProposal.title" class="w-full max-h-56 object-cover rounded-sm border border-slate-200" />
                        <div class="grid grid-cols-2 gap-3 text-xs">
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Lokasi</span>
                                <strong class="text-slate-900">{{ selectedProposal.village_name }}, Kec. {{ selectedProposal.district_name }}</strong>
                                <span v-if="selectedProposal.location_detail" class="block text-[11px] text-slate-500 mt-0.5">{{ selectedProposal.location_detail }}</span>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Volume &amp; Estimasi Pagu</span>
                                <strong class="text-[#024425] tabular-nums">{{ formatRupiah(selectedProposal.estimated_budget) }}</strong>
                                <span v-if="selectedProposal.volume_unit" class="block text-[11px] text-slate-500 mt-0.5">Volume: {{ selectedProposal.volume_unit }}</span>
                            </div>
                        </div>
                        <div class="prose prose-sm max-w-none text-xs sm:text-sm text-slate-700 leading-relaxed" v-html="selectedProposal.description" />
                        <div v-if="selectedProposal.proposal_pdf_path" class="space-y-2">
                            <div class="flex items-center justify-between gap-2">
                                <span class="text-xs font-extrabold text-[#024425] inline-flex items-center gap-1.5">
                                    <FileText class="w-3.5 h-3.5 text-rose-600" />
                                    <span>Berkas Proposal Usulan (PDF)</span>
                                </span>
                                <a
                                    :href="selectedProposal.proposal_pdf_path"
                                    download
                                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold"
                                >
                                    <Download class="w-3 h-3" />
                                    <span>Unduh PDF</span>
                                </a>
                            </div>
                            <iframe
                                :src="selectedProposal.proposal_pdf_path"
                                title="Pratinjau Berkas Usulan PDF"
                                class="w-full h-80 rounded-sm border border-slate-200 bg-slate-100"
                            />
                        </div>
                        <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3.5 text-xs space-y-1">
                            <div class="flex items-center gap-1.5 font-bold text-[#024425]">
                                <Building2 class="w-4 h-4 text-[#006c3a]" />
                                <span>OPD Tujuan / Pengampu: {{ selectedProposal.target_opd }}</span>
                            </div>
                            <div class="text-slate-500">
                                Pengusul: <strong>{{ selectedProposal.proposer_name }}</strong> ({{ selectedProposal.proposer_role }})
                            </div>
                        </div>
                        <div v-if="selectedProposal.verifier_notes" class="rounded-sm bg-emerald-50 border border-emerald-200 p-3.5 text-xs text-[#024425]">
                            <span class="block text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a] mb-0.5">Catatan Verifikator / Hasil Forum</span>
                            <p class="leading-relaxed">{{ selectedProposal.verifier_notes }}</p>
                        </div>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end">
                        <button type="button" class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer" @click="selectedProposal = null">
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

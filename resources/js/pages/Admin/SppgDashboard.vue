<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import AdminLayout from '@/layouts/AdminLayout.vue';
import {
    ClipboardCheck,
    ShieldCheck,
    Clock,
    AlertTriangle,
    CheckCircle2,
    FileText,
    ArrowRight,
    MapPin,
    BookOpen,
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

interface SppgStats {
    total: number;
    menunggu_kecamatan: number;
    menunggu_kabupaten: number;
    perlu_revisi: number;
    terbit_publik: number;
    avg_score: number;
}

interface RecentAuditItem {
    id: string;
    sppg_name: string;
    sppg_id_code: string;
    district_name: string;
    village_name?: string | null;
    inspection_date: string;
    total_score: number;
    grade: string;
    recommendation: string;
    workflow_status: string;
    kecamatan_notes?: string | null;
    kabupaten_notes?: string | null;
}

const props = defineProps<{
    currentUser: CurrentUser;
    sppgStats: SppgStats;
    recentAudits: RecentAuditItem[];
}>();

const workflowBadge = (st: string) => {
    switch (st) {
        case 'published':
            return { label: 'Terbit Publik', cls: 'bg-emerald-50 text-emerald-800 border-emerald-200' };
        case 'kecamatan_verified':
            return { label: 'Verifikasi Kabupaten', cls: 'bg-sky-50 text-sky-800 border-sky-200' };
        case 'kecamatan_revision':
            return { label: 'Revisi Kecamatan', cls: 'bg-rose-50 text-rose-800 border-rose-200' };
        case 'kabupaten_revision':
            return { label: 'Revisi Kabupaten', cls: 'bg-amber-50 text-amber-800 border-amber-200' };
        default:
            return { label: 'Menunggu Kecamatan', cls: 'bg-slate-100 text-slate-700 border-slate-200' };
    }
};
</script>

<template>
    <Head title="Dashboard Pengelola SPPG MBG" />

    <AdminLayout
        title="Dashboard Pengelola SPPG (MBG)"
        :breadcrumbs="[{ label: 'Dashboard Pengelola SPPG' }]"
    >
        <div class="space-y-6">
            <!-- Hero Banner Tapis Pringsewu -->
            <section class="relative overflow-hidden rounded-xl border border-[#024425]/15 bg-[#024425] text-white shadow-sm">
                <img
                    src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                    alt=""
                    aria-hidden="true"
                    class="absolute inset-0 w-full h-full object-cover opacity-20 mix-blend-luminosity pointer-events-none"
                />
                <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/95 via-[#024425]/85 to-[#006c3a]/75 pointer-events-none" />

                <div class="relative p-6 sm:p-8 flex flex-col lg:flex-row lg:items-center justify-between gap-6">
                    <div class="space-y-2 max-w-2xl">
                        <div class="inline-flex items-center gap-2 px-3 py-1 rounded-md bg-white/10 border border-white/20 text-[11px] font-bold text-emerald-100">
                            <ShieldCheck class="w-3.5 h-3.5 text-emerald-300" />
                            <span>Portal Pengelola Dapur SPPG • Program Makan Bergizi Gratis (MBG)</span>
                        </div>
                        <h1 class="text-xl sm:text-2xl font-extrabold tracking-tight leading-snug">
                            Selamat Datang, {{ props.currentUser.name }}
                        </h1>
                        <p class="text-xs sm:text-sm text-emerald-100/90 leading-relaxed">
                            Wilayah Tugas:
                            <strong class="text-white">
                                Kec. {{ props.currentUser.district_name || 'Kabupaten Pringsewu' }}
                                <template v-if="props.currentUser.village_name"> • {{ props.currentUser.village_name }}</template>
                            </strong>.
                            Isi formulir Self-Asesmen 14 indikator resmi Badan Gizi Nasional (BGN), pantau status verifikasi bertingkat, dan unduh dokumen PDF kelayakan operasional.
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2.5 shrink-0">
                        <Link
                            href="/admin/audit-sppg"
                            class="inline-flex items-center gap-2 px-5 py-3 rounded-lg bg-white text-[#024425] hover:bg-emerald-50 text-xs font-extrabold shadow-sm transition-colors"
                        >
                            <ClipboardCheck class="w-4 h-4 text-[#006c3a]" />
                            <span>Buka Self-Asesmen SPPG</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                        <a
                            href="/audit-sppg"
                            target="_blank"
                            class="inline-flex items-center gap-2 px-4 py-3 rounded-lg bg-white/10 hover:bg-white/20 border border-white/25 text-white text-xs font-bold transition-colors"
                        >
                            <MapPin class="w-4 h-4 text-emerald-200" />
                            <span>Peta Publik MBG</span>
                        </a>
                    </div>
                </div>
            </section>

            <!-- KPI Cards -->
            <section class="grid grid-cols-2 lg:grid-cols-5 gap-3 sm:gap-4">
                <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-xs">
                    <div class="flex items-center justify-between text-slate-500 text-[11px] font-bold">
                        <span>Total Self-Asesmen</span>
                        <ClipboardCheck class="w-4 h-4 text-[#006c3a]" />
                    </div>
                    <p class="text-2xl font-black text-[#024425] mt-2">{{ props.sppgStats.total }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Rata-rata skor {{ props.sppgStats.avg_score }}%</p>
                </div>

                <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-xs">
                    <div class="flex items-center justify-between text-slate-500 text-[11px] font-bold">
                        <span>Menunggu Kecamatan</span>
                        <Clock class="w-4 h-4 text-amber-500" />
                    </div>
                    <p class="text-2xl font-black text-amber-700 mt-2">{{ props.sppgStats.menunggu_kecamatan }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Tahap verifikasi kec.</p>
                </div>

                <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-xs">
                    <div class="flex items-center justify-between text-slate-500 text-[11px] font-bold">
                        <span>Menunggu Kabupaten</span>
                        <ShieldCheck class="w-4 h-4 text-sky-600" />
                    </div>
                    <p class="text-2xl font-black text-sky-700 mt-2">{{ props.sppgStats.menunggu_kabupaten }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Validasi Satgas Kab.</p>
                </div>

                <div class="bg-white rounded-xl border border-rose-200/80 p-4 shadow-xs">
                    <div class="flex items-center justify-between text-rose-600 text-[11px] font-bold">
                        <span>Perlu Revisi</span>
                        <AlertTriangle class="w-4 h-4 text-rose-600" />
                    </div>
                    <p class="text-2xl font-black text-rose-700 mt-2">{{ props.sppgStats.perlu_revisi }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Segera lengkapi catatan</p>
                </div>

                <div class="col-span-2 lg:col-span-1 bg-emerald-50/70 rounded-xl border border-emerald-200 p-4 shadow-xs">
                    <div class="flex items-center justify-between text-[#024425] text-[11px] font-bold">
                        <span>Terbit Publik</span>
                        <CheckCircle2 class="w-4 h-4 text-[#006c3a]" />
                    </div>
                    <p class="text-2xl font-black text-[#024425] mt-2">{{ props.sppgStats.terbit_publik }}</p>
                    <p class="text-[11px] text-emerald-800 mt-0.5">Tampil di peta publik</p>
                </div>
            </section>

            <!-- Alur Validasi Bertingkat 3 Tahap -->
            <section class="bg-white rounded-xl border border-slate-200 p-5 shadow-xs space-y-4">
                <div class="flex items-center gap-2">
                    <BookOpen class="w-4 h-4 text-[#006c3a]" />
                    <h2 class="text-sm font-extrabold text-[#024425]">Alur Validasi Bertingkat Audit Kelayakan SPPG</h2>
                </div>
                <div class="grid grid-cols-1 md:grid-cols-3 gap-3">
                    <div class="rounded-lg border border-slate-200 bg-slate-50/70 p-4 space-y-1">
                        <span class="inline-block px-2 py-0.5 rounded bg-[#024425] text-white text-[10px] font-extrabold">TAHAP 1</span>
                        <h3 class="text-xs font-extrabold text-slate-900">Self-Asesmen Pengelola SPPG</h3>
                        <p class="text-[11px] text-slate-600 leading-relaxed">
                            Isi 14 indikator resmi BGN, tentukan koordinat dapur via peta satelit, lalu kirim untuk diverifikasi.
                        </p>
                    </div>
                    <div class="rounded-lg border border-slate-200 bg-slate-50/70 p-4 space-y-1">
                        <span class="inline-block px-2 py-0.5 rounded bg-sky-700 text-white text-[10px] font-extrabold">TAHAP 2</span>
                        <h3 class="text-xs font-extrabold text-slate-900">Verifikasi / Audit Kecamatan</h3>
                        <p class="text-[11px] text-slate-600 leading-relaxed">
                            Operator Kecamatan memantau, memeriksa kesesuaian lapangan, menyetujui, atau meminta perbaikan.
                        </p>
                    </div>
                    <div class="rounded-lg border border-emerald-200 bg-emerald-50/60 p-4 space-y-1">
                        <span class="inline-block px-2 py-0.5 rounded bg-[#006c3a] text-white text-[10px] font-extrabold">TAHAP 3</span>
                        <h3 class="text-xs font-extrabold text-[#024425]">Pengesahan Kabupaten &amp; Publikasi</h3>
                        <p class="text-[11px] text-emerald-900/80 leading-relaxed">
                            BAPPERIDA / Satgas MBG Kabupaten mengesahkan hasil akhir agar tampil real-time di Peta Publik &amp; PDF resmi.
                        </p>
                    </div>
                </div>
            </section>

            <!-- Daftar Terbaru Self-Asesmen Milik Pengelola -->
            <section class="bg-white rounded-xl border border-slate-200 shadow-xs overflow-hidden">
                <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between gap-3">
                    <div>
                        <h2 class="text-sm font-extrabold text-[#024425]">Riwayat Self-Asesmen Dapur SPPG Anda</h2>
                        <p class="text-[11px] text-slate-500">Klik tombol PDF untuk mengunduh formulir standar BGN 1 lembar A4.</p>
                    </div>
                    <Link
                        href="/admin/audit-sppg"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors"
                    >
                        <span>Kelola &amp; Isi Self-Asesmen</span>
                    </Link>
                </div>

                <div v-if="props.recentAudits.length === 0" class="p-8 text-center space-y-2">
                    <p class="text-sm font-bold text-slate-700">Belum ada data Self-Asesmen SPPG.</p>
                    <p class="text-xs text-slate-500">Mulai pengisian formulir 14 indikator BGN melalui menu Self-Asesmen SPPG.</p>
                </div>

                <div v-else class="divide-y divide-slate-100">
                    <div
                        v-for="item in props.recentAudits"
                        :key="item.id"
                        class="px-5 py-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70 transition-colors"
                    >
                        <div class="space-y-1 min-w-0">
                            <div class="flex flex-wrap items-center gap-2">
                                <span class="text-sm font-extrabold text-slate-900 truncate">{{ item.sppg_name }}</span>
                                <span class="text-[10px] font-mono px-2 py-0.5 rounded bg-slate-100 text-slate-600 border border-slate-200">
                                    {{ item.sppg_id_code }}
                                </span>
                                <span
                                    :class="[workflowBadge(item.workflow_status).cls, 'text-[10px] font-bold px-2 py-0.5 rounded border']"
                                >
                                    {{ workflowBadge(item.workflow_status).label }}
                                </span>
                            </div>
                            <p class="text-xs text-slate-500">
                                Kec. {{ item.district_name }}
                                <template v-if="item.village_name"> • {{ item.village_name }}</template>
                                • Tanggal {{ item.inspection_date }}
                            </p>
                            <p v-if="item.kecamatan_notes || item.kabupaten_notes" class="text-[11px] text-amber-800 bg-amber-50 border border-amber-200/80 rounded px-2.5 py-1 inline-block">
                                Catatan: {{ item.kabupaten_notes || item.kecamatan_notes }}
                            </p>
                        </div>

                        <div class="flex items-center gap-2.5 shrink-0">
                            <div class="text-right pr-2">
                                <span class="block text-base font-black text-[#024425]">{{ item.total_score }}%</span>
                                <span class="block text-[10px] font-bold text-[#006c3a]">{{ item.grade }}</span>
                            </div>
                            <a
                                :href="`/audit-sppg/${item.id}/pdf`"
                                target="_blank"
                                class="inline-flex items-center gap-1.5 px-3 py-2 rounded-lg border border-slate-200 bg-white hover:bg-emerald-50 text-slate-700 hover:text-[#024425] text-xs font-bold transition-colors"
                            >
                                <FileText class="w-3.5 h-3.5 text-[#006c3a]" />
                                <span>PDF</span>
                            </a>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Users,
    TrendingDown,
    Layers,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
} from 'lucide-vue-next';

interface PovertyTrendItem {
    id: string;
    year: number;
    poverty_rate: number;
    poor_population_thousands: number;
    poverty_line_idr: number;
    depth_index_p1: number;
    severity_index_p2: number;
    target_rate: number;
    notes: string | null;
}

interface PovertyProgramItem {
    id: string;
    pillar: string;
    title: string;
    accent_color: string;
    target_group: string;
    progress_percent: number;
    lead_opd: string;
    summary: string;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    trends: PovertyTrendItem[];
    programs: PovertyProgramItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Penanggulangan Kemiskinan' },
];

const activeTab = ref<'trends' | 'programs'>('trends');

// --- TAB 1: TREN KEMISKINAN BPS TAHUNAN ---
const editingTrendId = ref<string | null>(null);
const trendForm = useForm({
    year: 2026,
    poverty_rate: 7.6,
    poor_population_thousands: 31.5,
    poverty_line_idr: 630000,
    depth_index_p1: 0.6,
    severity_index_p2: 0.14,
    target_rate: 7.8,
    notes: '',
});

const startEditTrend = (t: PovertyTrendItem) => {
    editingTrendId.value = t.id;
    trendForm.year = t.year;
    trendForm.poverty_rate = t.poverty_rate;
    trendForm.poor_population_thousands = t.poor_population_thousands;
    trendForm.poverty_line_idr = t.poverty_line_idr;
    trendForm.depth_index_p1 = t.depth_index_p1;
    trendForm.severity_index_p2 = t.severity_index_p2;
    trendForm.target_rate = t.target_rate;
    trendForm.notes = t.notes ?? '';
    trendForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditTrend = () => {
    editingTrendId.value = null;
    trendForm.reset();
    trendForm.year = 2026;
    trendForm.poverty_rate = 7.6;
    trendForm.poor_population_thousands = 31.5;
    trendForm.poverty_line_idr = 630000;
    trendForm.depth_index_p1 = 0.6;
    trendForm.severity_index_p2 = 0.14;
    trendForm.target_rate = 7.8;
    trendForm.clearErrors();
};

const submitTrend = () => {
    if (trendForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingTrendId.value ? 'Data Kemiskinan Diperbarui' : 'Data Kemiskinan Ditambahkan',
                'Series indikator kemiskinan BPS berhasil disimpan ke MariaDB.'
            );
            cancelEditTrend();
        },
        onError: () => notify.error('Gagal Menyimpan', 'Periksa kembali angka indikator kemiskinan.'),
    };
    if (editingTrendId.value) {
        trendForm.put(`/admin/kemiskinan/tren/${editingTrendId.value}`, opts);
    } else {
        trendForm.post('/admin/kemiskinan/tren', opts);
    }
};

const deleteTrend = async (t: PovertyTrendItem) => {
    const ok = await confirmAction({
        title: `Hapus Data Kemiskinan Tahun ${t.year}?`,
        text: 'Data tahun ini akan dihapus dari grafik tren kemiskinan publik.',
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/kemiskinan/tren/${t.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `Data kemiskinan tahun ${t.year} berhasil dihapus.`);
            if (editingTrendId.value === t.id) cancelEditTrend();
        },
    });
};

// --- TAB 2: PROGRAM & STRATEGI TKPKD ---
const editingProgramId = ref<string | null>(null);
const togglingProgramId = ref<string | null>(null);
const pillarFilter = ref<string>('all');

const pillarOptions = [
    { value: 'perlindungan_sosial', label: 'Perlindungan Sosial', color: '#b45309' },
    { value: 'pemberdayaan_ekonomi', label: 'Pemberdayaan Ekonomi', color: '#006c3a' },
    { value: 'infrastruktur_dasar', label: 'Infrastruktur Dasar', color: '#0369a1' },
    { value: 'kolaborasi_tkpkd', label: 'Kolaborasi & Kemitraan', color: '#024425' },
];

const pillarLabel = (p: string) => pillarOptions.find((o) => o.value === p)?.label ?? p;

const filteredPrograms = computed(() => {
    if (pillarFilter.value === 'all') return props.programs;
    return props.programs.filter((p) => p.pillar === pillarFilter.value);
});

const programForm = useForm({
    pillar: 'perlindungan_sosial',
    title: '',
    accent_color: '#b45309',
    target_group: '',
    progress_percent: 90.0,
    lead_opd: '',
    summary: '',
    sort_order: 9,
    is_active: true,
});

const onPillarChange = () => {
    const found = pillarOptions.find((o) => o.value === programForm.pillar);
    if (found && !editingProgramId.value) {
        programForm.accent_color = found.color;
    }
};

const startEditProgram = (p: PovertyProgramItem) => {
    editingProgramId.value = p.id;
    programForm.pillar = p.pillar;
    programForm.title = p.title;
    programForm.accent_color = p.accent_color || '#024425';
    programForm.target_group = p.target_group;
    programForm.progress_percent = p.progress_percent;
    programForm.lead_opd = p.lead_opd;
    programForm.summary = p.summary;
    programForm.sort_order = p.sort_order;
    programForm.is_active = p.is_active;
    programForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditProgram = () => {
    editingProgramId.value = null;
    programForm.reset();
    programForm.pillar = 'perlindungan_sosial';
    programForm.accent_color = '#b45309';
    programForm.progress_percent = 90.0;
    programForm.is_active = true;
    programForm.clearErrors();
};

const submitProgram = () => {
    if (programForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingProgramId.value ? 'Program TKPKD Diperbarui' : 'Program TKPKD Ditambahkan',
                'Program penanggulangan kemiskinan berhasil disimpan.'
            );
            cancelEditProgram();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    };
    if (editingProgramId.value) {
        programForm.put(`/admin/kemiskinan/program/${editingProgramId.value}`, opts);
    } else {
        programForm.post('/admin/kemiskinan/program', opts);
    }
};

const toggleProgram = (p: PovertyProgramItem) => {
    if (togglingProgramId.value) return;
    togglingProgramId.value = p.id;
    router.patch(
        `/admin/kemiskinan/program/${p.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `"${p.title}" diperbarui.`),
            onFinish: () => {
                togglingProgramId.value = null;
            },
        }
    );
};

const deleteProgram = async (p: PovertyProgramItem) => {
    const ok = await confirmAction({
        title: 'Hapus Program Kemiskinan?',
        text: `"${p.title}" akan dihapus dari halaman publik Penanggulangan Kemiskinan.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/kemiskinan/program/${p.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `"${p.title}" berhasil dihapus.`);
            if (editingProgramId.value === p.id) cancelEditProgram();
        },
    });
};
</script>

<template>
    <Head title="Penanggulangan Kemiskinan - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Penanggulangan Kemiskinan" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Data Kemiskinan (BPS &amp; TKPKD) Kabupaten Pringsewu
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Perbarui series indikator kemiskinan BPS (P0, P1, P2, Garis Kemiskinan) serta program lintas OPD TKPKD.
                    </p>
                </div>
                <a
                    href="/kemiskinan"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Users class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'trends'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'trends'"
                >
                    <TrendingDown class="w-4 h-4" />
                    <span>Tren Kemiskinan BPS ({{ trends.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'programs'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'programs'"
                >
                    <Layers class="w-4 h-4" />
                    <span>Program &amp; Strategi TKPKD ({{ programs.length }})</span>
                </button>
            </div>

            <!-- TAB 1: TREN BPS -->
            <div v-if="activeTab === 'trends'" class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingTrendId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingTrendId ? `Ubah Data Kemiskinan Tahun ${trendForm.year}` : 'Tambah Data Indikator Kemiskinan Tahunan' }}</span>
                        </h3>
                        <button v-if="editingTrendId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEditTrend">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitTrend" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun *</label>
                            <input v-model.number="trendForm.year" type="number" min="2015" max="2045" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">P0 (%)</label>
                            <input v-model.number="trendForm.poverty_rate" type="number" step="0.01" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Target (%)</label>
                            <input v-model.number="trendForm.target_rate" type="number" step="0.01" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jiwa (Ribu)</label>
                            <input v-model.number="trendForm.poor_population_thousands" type="number" step="0.01" min="0" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Garis Kemiskinan (Rp/kapita/bln)</label>
                            <input v-model.number="trendForm.poverty_line_idr" type="number" min="0" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Indeks P1</label>
                            <input v-model.number="trendForm.depth_index_p1" type="number" step="0.01" min="0" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Indeks P2</label>
                            <input v-model.number="trendForm.severity_index_p2" type="number" step="0.01" min="0" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Catatan Rilis BPS</label>
                            <input v-model="trendForm.notes" type="text" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3 flex items-end justify-end">
                            <button type="submit" :disabled="trendForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="trendForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingTrendId ? 'Simpan Perubahan' : 'Tambah Tahun' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="overflow-x-auto">
                        <table class="w-full text-left border-collapse">
                            <thead>
                                <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                    <th class="px-4 py-3">Tahun</th>
                                    <th class="px-4 py-3 text-right">P0 (%)</th>
                                    <th class="px-4 py-3 text-right">Target</th>
                                    <th class="px-4 py-3 text-right">Penduduk (rb)</th>
                                    <th class="px-4 py-3 text-right">Garis Kemiskinan</th>
                                    <th class="px-4 py-3 text-right">P1 / P2</th>
                                    <th class="px-4 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100 text-xs">
                                <tr v-for="t in trends" :key="t.id" class="hover:bg-slate-50/70">
                                    <td class="px-4 py-3 font-extrabold text-[#024425] tabular-nums">{{ t.year }}</td>
                                    <td class="px-4 py-3 text-right font-extrabold text-slate-900 tabular-nums">{{ t.poverty_rate }}%</td>
                                    <td class="px-4 py-3 text-right text-amber-700 font-bold tabular-nums">{{ t.target_rate }}%</td>
                                    <td class="px-4 py-3 text-right tabular-nums">{{ t.poor_population_thousands }} rb</td>
                                    <td class="px-4 py-3 text-right tabular-nums">Rp {{ t.poverty_line_idr.toLocaleString('id-ID') }}</td>
                                    <td class="px-4 py-3 text-right tabular-nums">{{ t.depth_index_p1 }} / {{ t.severity_index_p2 }}</td>
                                    <td class="px-4 py-3 text-right whitespace-nowrap">
                                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] mr-1 cursor-pointer" @click="startEditTrend(t)">
                                            <Pencil class="w-3.5 h-3.5" />
                                        </button>
                                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteTrend(t)">
                                            <Trash2 class="w-3.5 h-3.5" />
                                        </button>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>
            </div>

            <!-- TAB 2: PROGRAM TKPKD -->
            <div v-else class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingProgramId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingProgramId ? 'Ubah Program TKPKD' : 'Tambah Program Penanggulangan Kemiskinan' }}</span>
                        </h3>
                        <button v-if="editingProgramId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEditProgram">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitProgram" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Pilar Strategi *</label>
                            <select v-model="programForm.pillar" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]" @change="onPillarChange">
                                <option v-for="p in pillarOptions" :key="p.value" :value="p.value">{{ p.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama Program / Intervensi *</label>
                            <input v-model="programForm.title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Warna Aksen</label>
                            <div class="flex items-center gap-2">
                                <input v-model="programForm.accent_color" type="color" class="h-8 w-10 rounded-xs border border-slate-300 cursor-pointer" />
                                <input v-model="programForm.accent_color" type="text" class="w-full px-2 py-1.5 rounded-md border border-slate-300 text-[11px] font-mono outline-none" />
                            </div>
                        </div>

                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kelompok Sasaran</label>
                            <input v-model="programForm.target_group" type="text" placeholder="KPM Desil 1–2 / UMKM..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">OPD Pengampu</label>
                            <input v-model="programForm.lead_opd" type="text" placeholder="Dinas Sosial, BAPPERIDA..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Progres (%)</label>
                            <input v-model.number="programForm.progress_percent" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                            <input v-model.number="programForm.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan Program *</label>
                            <textarea v-model="programForm.summary" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="programForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan di halaman publik /kemiskinan</span>
                            </label>
                            <button type="submit" :disabled="programForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="programForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingProgramId ? 'Simpan Perubahan' : 'Tambah Program' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Daftar Program TKPKD ({{ filteredPrograms.length }})
                        </h3>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button type="button" :class="[pillarFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="pillarFilter = 'all'">
                                Semua ({{ programs.length }})
                            </button>
                            <button v-for="p in pillarOptions" :key="p.value" type="button" :class="[pillarFilter === p.value ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="pillarFilter = p.value">
                                {{ p.label }}
                            </button>
                        </div>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li v-for="p in filteredPrograms" :key="p.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase" :style="{ backgroundColor: p.accent_color || '#024425' }">
                                        {{ pillarLabel(p.pillar) }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[10px] font-extrabold tabular-nums">
                                        {{ p.progress_percent }}%
                                    </span>
                                    <span :class="[p.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                        <CheckCircle2 v-if="p.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ p.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ p.title }}</h4>
                                <p class="text-[11px] text-slate-500 line-clamp-1">{{ p.lead_opd }} — {{ p.summary }}</p>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button type="button" :disabled="togglingProgramId === p.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="toggleProgram(p)">
                                    {{ p.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEditProgram(p)">
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteProgram(p)">
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>
            </div>
        </div>
    </AdminLayout>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    BarChart3,
    LineChart,
    ExternalLink,
} from 'lucide-vue-next';

interface IndicatorItem {
    id: string;
    section: string;
    code: string;
    title: string;
    value_display: string;
    numeric_value: number;
    unit: string;
    delta_label: string | null;
    target_label: string | null;
    progress_percent: number;
    status_tone: string;
    year: number;
    notes: string | null;
    sort_order: number;
    is_active: boolean;
}

interface TrendItem {
    id: string;
    indicator_code: string;
    indicator_name: string;
    unit: string;
    year: number;
    realization: number;
    target: number;
    sort_order: number;
}

interface Props {
    indicators: IndicatorItem[];
    trends: TrendItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Capaian Pembangunan' },
];

const activeTab = ref<'indicators' | 'trends'>('indicators');
const filterSection = ref('all');
const filterTrendCode = ref('all');

// --- FORM INDIKATOR ---
const editingIndicatorId = ref<string | null>(null);
const togglingId = ref<string | null>(null);

const indicatorForm = useForm({
    section: 'makro',
    code: '',
    title: '',
    value_display: '',
    numeric_value: 0,
    unit: '%',
    delta_label: '',
    target_label: '',
    progress_percent: 85,
    status_tone: 'positive',
    year: 2025,
    notes: '',
    sort_order: 1,
    is_active: true,
});

const sectionOptions = [
    { value: 'makro', label: 'Indikator Makro Utama' },
    { value: 'infrastruktur', label: 'Infrastruktur Daerah' },
    { value: 'sosial', label: 'Sosial & SDM' },
    { value: 'ekonomi', label: 'Ekonomi Daerah' },
    { value: 'lingkungan', label: 'Lingkungan Hidup' },
];

const filteredIndicators = computed(() => {
    if (filterSection.value === 'all') return props.indicators;
    return props.indicators.filter((i) => i.section === filterSection.value);
});

const startEditIndicator = (item: IndicatorItem) => {
    editingIndicatorId.value = item.id;
    indicatorForm.section = item.section;
    indicatorForm.code = item.code;
    indicatorForm.title = item.title;
    indicatorForm.value_display = item.value_display;
    indicatorForm.numeric_value = item.numeric_value;
    indicatorForm.unit = item.unit;
    indicatorForm.delta_label = item.delta_label ?? '';
    indicatorForm.target_label = item.target_label ?? '';
    indicatorForm.progress_percent = item.progress_percent;
    indicatorForm.status_tone = item.status_tone;
    indicatorForm.year = item.year;
    indicatorForm.notes = item.notes ?? '';
    indicatorForm.sort_order = item.sort_order;
    indicatorForm.is_active = item.is_active;
    indicatorForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditIndicator = () => {
    editingIndicatorId.value = null;
    indicatorForm.reset();
    indicatorForm.section = 'makro';
    indicatorForm.unit = '%';
    indicatorForm.progress_percent = 85;
    indicatorForm.status_tone = 'positive';
    indicatorForm.year = 2025;
    indicatorForm.sort_order = 1;
    indicatorForm.is_active = true;
    indicatorForm.clearErrors();
};

const submitIndicator = () => {
    if (indicatorForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingIndicatorId.value ? 'Indikator Diperbarui' : 'Indikator Ditambahkan',
                'Data capaian pembangunan berhasil disimpan ke MariaDB.'
            );
            cancelEditIndicator();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    };
    if (editingIndicatorId.value) {
        indicatorForm.put(`/admin/capaian-pembangunan/indikator/${editingIndicatorId.value}`, opts);
    } else {
        indicatorForm.post('/admin/capaian-pembangunan/indikator', opts);
    }
};

const toggleIndicator = (item: IndicatorItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;
    router.patch(
        `/admin/capaian-pembangunan/indikator/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `Indikator "${item.title}" diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const deleteIndicator = async (item: IndicatorItem) => {
    const ok = await confirmAction({
        title: 'Hapus Indikator?',
        text: `Indikator "${item.title}" akan dihapus dari halaman Capaian Pembangunan.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/capaian-pembangunan/indikator/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Indikator Dihapus', 'Data indikator telah dihapus.');
            if (editingIndicatorId.value === item.id) cancelEditIndicator();
        },
    });
};

// --- FORM GRAFIK TREN ---
const editingTrendId = ref<string | null>(null);

const trendForm = useForm({
    indicator_code: 'LPE',
    indicator_name: 'Pertumbuhan Ekonomi Daerah',
    unit: '%',
    year: 2026,
    realization: 5.25,
    target: 5.5,
    sort_order: 7,
});

const trendCodes = computed(() => {
    const set = new Set(props.trends.map((t) => t.indicator_code));
    return Array.from(set);
});

const filteredTrends = computed(() => {
    if (filterTrendCode.value === 'all') return props.trends;
    return props.trends.filter((t) => t.indicator_code === filterTrendCode.value);
});

const startEditTrend = (t: TrendItem) => {
    editingTrendId.value = t.id;
    trendForm.indicator_code = t.indicator_code;
    trendForm.indicator_name = t.indicator_name;
    trendForm.unit = t.unit;
    trendForm.year = t.year;
    trendForm.realization = t.realization;
    trendForm.target = t.target;
    trendForm.sort_order = t.sort_order;
    trendForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditTrend = () => {
    editingTrendId.value = null;
    trendForm.reset();
    trendForm.indicator_code = 'LPE';
    trendForm.indicator_name = 'Pertumbuhan Ekonomi Daerah';
    trendForm.unit = '%';
    trendForm.year = 2026;
    trendForm.realization = 5.25;
    trendForm.target = 5.5;
    trendForm.sort_order = 7;
    trendForm.clearErrors();
};

const submitTrend = () => {
    if (trendForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingTrendId.value ? 'Data Tren Diperbarui' : 'Data Tren Ditambahkan',
                'Titik data grafik tren tahunan berhasil disimpan.'
            );
            cancelEditTrend();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    };
    if (editingTrendId.value) {
        trendForm.put(`/admin/capaian-pembangunan/tren/${editingTrendId.value}`, opts);
    } else {
        trendForm.post('/admin/capaian-pembangunan/tren', opts);
    }
};

const deleteTrend = async (t: TrendItem) => {
    const ok = await confirmAction({
        title: 'Hapus Titik Data Tren?',
        text: `Data grafik ${t.indicator_code} tahun ${t.year} akan dihapus.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/capaian-pembangunan/tren/${t.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Tren Dihapus', 'Titik grafik berhasil dihapus.');
            if (editingTrendId.value === t.id) cancelEditTrend();
        },
    });
};
</script>

<template>
    <Head title="Capaian Pembangunan - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Capaian Pembangunan" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Input Manual Data Capaian Pembangunan
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Kelola angka indikator makro, 4 klaster sektoral, dan titik grafik tren multi-tahun secara manual.
                    </p>
                </div>
                <a
                    href="/capaian-pembangunan"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <BarChart3 class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Switcher Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'indicators'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold transition-colors cursor-pointer',
                    ]"
                    @click="activeTab = 'indicators'"
                >
                    <BarChart3 class="w-4 h-4" />
                    <span>Indikator Makro &amp; Sektoral ({{ indicators.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'trends'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold transition-colors cursor-pointer',
                    ]"
                    @click="activeTab = 'trends'"
                >
                    <LineChart class="w-4 h-4" />
                    <span>Data Grafik Tren Tahunan ({{ trends.length }})</span>
                </button>
            </div>

            <!-- TAB 1: INDIKATOR MAKRO & SEKTORAL -->
            <div v-if="activeTab === 'indicators'" class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingIndicatorId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingIndicatorId ? 'Ubah Indikator Capaian' : 'Tambah Indikator Baru' }}</span>
                        </h3>
                        <button
                            v-if="editingIndicatorId"
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="cancelEditIndicator"
                        >
                            <X class="w-3.5 h-3.5" />
                            <span>Batal Ubah</span>
                        </button>
                    </div>

                    <form @submit.prevent="submitIndicator" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Klaster / Bagian *</label>
                            <select
                                v-model="indicatorForm.section"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold text-slate-800 outline-none focus:border-[#006c3a]"
                            >
                                <option v-for="opt in sectionOptions" :key="opt.value" :value="opt.value">
                                    {{ opt.label }}
                                </option>
                            </select>
                        </div>

                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kode Indikator *</label>
                            <input
                                v-model="indicatorForm.code"
                                type="text"
                                required
                                placeholder="Contoh: LPE / IPM / INFRA_JALAN"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold uppercase outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama Indikator *</label>
                            <input
                                v-model="indicatorForm.title"
                                type="text"
                                required
                                placeholder="Contoh: Pertumbuhan Ekonomi Daerah"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tampilan Angka *</label>
                            <input
                                v-model="indicatorForm.value_display"
                                type="text"
                                required
                                placeholder="Contoh: 4,37% atau Rp 34,27 Juta"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Angka Numerik</label>
                            <input
                                v-model.number="indicatorForm.numeric_value"
                                type="number"
                                step="0.001"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Progress Bar (%)</label>
                            <input
                                v-model.number="indicatorForm.progress_percent"
                                type="number"
                                min="0"
                                max="100"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun Data</label>
                            <input
                                v-model.number="indicatorForm.year"
                                type="number"
                                min="2015"
                                max="2045"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Warna Status</label>
                            <select
                                v-model="indicatorForm.status_tone"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                            >
                                <option value="positive">Hijau (Tercapai / Positif)</option>
                                <option value="warning">Amber (Perlu Akselerasi)</option>
                                <option value="neutral">Netral (Slate)</option>
                            </select>
                        </div>

                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Keterangan Tren / Delta</label>
                            <input
                                v-model="indicatorForm.delta_label"
                                type="text"
                                placeholder="Contoh: +0,25% dari tahun sebelumnya"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Label Target</label>
                            <input
                                v-model="indicatorForm.target_label"
                                type="text"
                                placeholder="Contoh: Target > 5,50%"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Satuan</label>
                            <input
                                v-model="indicatorForm.unit"
                                type="text"
                                placeholder="%, Poin, Tahun"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                            <input
                                v-model.number="indicatorForm.sort_order"
                                type="number"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-8">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Catatan Singkat (Opsional)</label>
                            <input
                                v-model="indicatorForm.notes"
                                type="text"
                                placeholder="Penjelasan singkat sumber/metodologi indikator..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-4 flex items-end justify-between gap-3">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer pb-2">
                                <input v-model="indicatorForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan</span>
                            </label>
                            <button
                                type="submit"
                                :disabled="indicatorForm.processing"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] disabled:opacity-60 text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="indicatorForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingIndicatorId ? 'Simpan Perubahan' : 'Tambah Indikator' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <!-- List Indikator -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center gap-1.5">
                        <button
                            v-for="tab in [{ value: 'all', label: 'Semua' }, ...sectionOptions]"
                            :key="tab.value"
                            type="button"
                            :class="[
                                filterSection === tab.value
                                    ? 'bg-[#024425] text-white'
                                    : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="filterSection = tab.value"
                        >
                            {{ tab.label }}
                        </button>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li
                            v-for="item in filteredIndicators"
                            :key="item.id"
                            :class="[
                                editingIndicatorId === item.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50/70',
                                'px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3',
                            ]"
                        >
                            <div class="min-w-0 space-y-1">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold uppercase">
                                        {{ item.section }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                        {{ item.code }}
                                    </span>
                                    <span
                                        :class="[
                                            item.is_active
                                                ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                : 'bg-slate-100 text-slate-500 border-slate-200',
                                            'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                        ]"
                                    >
                                        <CheckCircle2 v-if="item.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ item.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                    <span class="text-[11px] text-slate-400">Tahun {{ item.year }}</span>
                                </div>
                                <div class="flex flex-wrap items-baseline gap-2">
                                    <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ item.title }}</h4>
                                    <span class="text-xs font-extrabold text-[#006c3a]">{{ item.value_display }}</span>
                                    <span v-if="item.target_label" class="text-[11px] text-slate-400">({{ item.target_label }})</span>
                                </div>
                            </div>

                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button
                                    type="button"
                                    :disabled="togglingId === item.id"
                                    class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                    @click="toggleIndicator(item)"
                                >
                                    {{ item.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button
                                    type="button"
                                    title="Ubah"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                    @click="startEditIndicator(item)"
                                >
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    title="Hapus"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                    @click="deleteIndicator(item)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>
            </div>

            <!-- TAB 2: DATA GRAFIK TREN TAHUNAN -->
            <div v-else class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingTrendId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingTrendId ? 'Ubah Titik Data Grafik' : 'Tambah Titik Data Grafik Tahunan' }}</span>
                        </h3>
                        <button
                            v-if="editingTrendId"
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="cancelEditTrend"
                        >
                            <X class="w-3.5 h-3.5" />
                            <span>Batal Ubah</span>
                        </button>
                    </div>

                    <form @submit.prevent="submitTrend" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kode Grafik *</label>
                            <input
                                v-model="trendForm.indicator_code"
                                type="text"
                                required
                                placeholder="LPE / IPM / TPT"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold uppercase outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Grafik Indikator *</label>
                            <input
                                v-model="trendForm.indicator_name"
                                type="text"
                                required
                                placeholder="Pertumbuhan Ekonomi Daerah"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-1">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Satuan</label>
                            <input
                                v-model="trendForm.unit"
                                type="text"
                                placeholder="%"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-1">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun *</label>
                            <input
                                v-model.number="trendForm.year"
                                type="number"
                                required
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Realisasi *</label>
                            <input
                                v-model.number="trendForm.realization"
                                type="number"
                                step="0.01"
                                required
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Target *</label>
                            <input
                                v-model.number="trendForm.target"
                                type="number"
                                step="0.01"
                                required
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-12 flex justify-end">
                            <button
                                type="submit"
                                :disabled="trendForm.processing"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] disabled:opacity-60 text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="trendForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingTrendId ? 'Simpan Perubahan' : 'Tambah Titik Grafik' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <!-- List Data Tren -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center gap-1.5">
                        <button
                            type="button"
                            :class="[
                                filterTrendCode === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-600',
                                'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="filterTrendCode = 'all'"
                        >
                            Semua Grafik
                        </button>
                        <button
                            v-for="code in trendCodes"
                            :key="code"
                            type="button"
                            :class="[
                                filterTrendCode === code ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-600',
                                'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="filterTrendCode = code"
                        >
                            {{ code }}
                        </button>
                    </div>

                    <div class="overflow-x-auto">
                        <table class="w-full text-left border-collapse text-xs">
                            <thead>
                                <tr class="bg-slate-50 border-b border-slate-200 text-[11px] font-extrabold uppercase text-slate-500">
                                    <th class="px-5 py-3">Kode</th>
                                    <th class="px-4 py-3">Nama Grafik</th>
                                    <th class="px-4 py-3">Tahun</th>
                                    <th class="px-4 py-3 text-right">Realisasi</th>
                                    <th class="px-4 py-3 text-right">Target</th>
                                    <th class="px-5 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100">
                                <tr
                                    v-for="t in filteredTrends"
                                    :key="t.id"
                                    :class="[
                                        editingTrendId === t.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50',
                                    ]"
                                >
                                    <td class="px-5 py-3 font-extrabold text-[#024425]">{{ t.indicator_code }}</td>
                                    <td class="px-4 py-3 font-semibold text-slate-700">{{ t.indicator_name }}</td>
                                    <td class="px-4 py-3 font-bold tabular-nums">{{ t.year }}</td>
                                    <td class="px-4 py-3 text-right font-extrabold text-[#006c3a] tabular-nums">
                                        {{ t.realization }} {{ t.unit }}
                                    </td>
                                    <td class="px-4 py-3 text-right font-semibold text-amber-700 tabular-nums">
                                        {{ t.target }} {{ t.unit }}
                                    </td>
                                    <td class="px-5 py-3 text-right">
                                        <div class="inline-flex items-center gap-1.5">
                                            <button
                                                type="button"
                                                title="Ubah"
                                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                                @click="startEditTrend(t)"
                                            >
                                                <Pencil class="w-3.5 h-3.5" />
                                            </button>
                                            <button
                                                type="button"
                                                title="Hapus"
                                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                                @click="deleteTrend(t)"
                                            >
                                                <Trash2 class="w-3.5 h-3.5" />
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>
            </div>
        </div>
    </AdminLayout>
</template>

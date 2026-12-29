<script setup lang="ts">
import { ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    ClipboardCheck,
    BarChart3,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
    PlayCircle,
    Image as ImageIcon,
    Upload,
} from 'lucide-vue-next';

interface SpmSectorItem {
    id: string;
    sector_code: string;
    title: string;
    accent_color: string;
    achieved_percent: number;
    target_percent: number;
    mutu_percent: number;
    penerima_percent: number;
    data_year: number;
    lead_opd: string;
    summary: string;
    service_types: string | null;
    sort_order: number;
    is_active: boolean;
}

interface SpmTrendItem {
    id: string;
    year: number;
    average_index: number;
    target_index: number;
    category_label: string;
    notes: string | null;
}

interface SpmMediaItem {
    id: string;
    media_type: string;
    sector_code: string;
    title: string;
    caption: string | null;
    youtube_url: string | null;
    image_path: string | null;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    sectors: SpmSectorItem[];
    trends: SpmTrendItem[];
    media: SpmMediaItem[];
}

defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Standar Pelayanan Minimal (SPM)' },
];

const activeTab = ref<'sectors' | 'trends' | 'media'>('sectors');

// --- TAB 1: 6 BIDANG SPM ---
const editingSectorId = ref<string | null>(null);
const togglingSectorId = ref<string | null>(null);

const codeOptions = [
    { value: 'pendidikan', label: 'Pendidikan' },
    { value: 'kesehatan', label: 'Kesehatan' },
    { value: 'pu', label: 'Pekerjaan Umum' },
    { value: 'perumahan', label: 'Perumahan Rakyat' },
    { value: 'trantibumlinmas', label: 'Trantibumlinmas' },
    { value: 'sosial', label: 'Sosial' },
];

const sectorForm = useForm({
    sector_code: 'pendidikan',
    title: '',
    accent_color: '#024425',
    achieved_percent: 95.0,
    target_percent: 100.0,
    mutu_percent: 94.0,
    penerima_percent: 96.0,
    data_year: 2025,
    lead_opd: '',
    summary: '',
    service_types: '',
    sort_order: 7,
    is_active: true,
});

const startEditSector = (s: SpmSectorItem) => {
    editingSectorId.value = s.id;
    sectorForm.sector_code = s.sector_code;
    sectorForm.title = s.title;
    sectorForm.accent_color = s.accent_color || '#024425';
    sectorForm.achieved_percent = s.achieved_percent;
    sectorForm.target_percent = s.target_percent;
    sectorForm.mutu_percent = s.mutu_percent;
    sectorForm.penerima_percent = s.penerima_percent;
    sectorForm.data_year = s.data_year;
    sectorForm.lead_opd = s.lead_opd;
    sectorForm.summary = s.summary;
    sectorForm.service_types = s.service_types ?? '';
    sectorForm.sort_order = s.sort_order;
    sectorForm.is_active = s.is_active;
    sectorForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditSector = () => {
    editingSectorId.value = null;
    sectorForm.reset();
    sectorForm.sector_code = 'pendidikan';
    sectorForm.accent_color = '#024425';
    sectorForm.achieved_percent = 95.0;
    sectorForm.target_percent = 100.0;
    sectorForm.mutu_percent = 94.0;
    sectorForm.penerima_percent = 96.0;
    sectorForm.data_year = 2025;
    sectorForm.is_active = true;
    sectorForm.clearErrors();
};

const submitSector = () => {
    if (sectorForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingSectorId.value ? 'Bidang SPM Diperbarui' : 'Bidang SPM Ditambahkan',
                'Capaian pelayanan dasar SPM berhasil disimpan ke MariaDB.'
            );
            cancelEditSector();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir SPM.');
        },
    };
    if (editingSectorId.value) {
        sectorForm.put(`/admin/spm/bidang/${editingSectorId.value}`, opts);
    } else {
        sectorForm.post('/admin/spm/bidang', opts);
    }
};

const toggleSector = (s: SpmSectorItem) => {
    if (togglingSectorId.value) return;
    togglingSectorId.value = s.id;
    router.patch(
        `/admin/spm/bidang/${s.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `"${s.title}" diperbarui.`),
            onFinish: () => {
                togglingSectorId.value = null;
            },
        }
    );
};

const deleteSector = async (s: SpmSectorItem) => {
    const ok = await confirmAction({
        title: 'Hapus Bidang SPM?',
        text: `"${s.title}" akan dihapus dari halaman publik Standar Pelayanan Minimal.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/spm/bidang/${s.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `"${s.title}" berhasil dihapus.`);
            if (editingSectorId.value === s.id) cancelEditSector();
        },
    });
};

// --- TAB 2: TREN INDEKS SPM TAHUNAN ---
const editingTrendId = ref<string | null>(null);
const trendForm = useForm({
    year: 2026,
    average_index: 94.5,
    target_index: 96.0,
    category_label: 'Tuntas Utama',
    notes: '',
});

const startEditTrend = (t: SpmTrendItem) => {
    editingTrendId.value = t.id;
    trendForm.year = t.year;
    trendForm.average_index = t.average_index;
    trendForm.target_index = t.target_index;
    trendForm.category_label = t.category_label;
    trendForm.notes = t.notes ?? '';
    trendForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditTrend = () => {
    editingTrendId.value = null;
    trendForm.reset();
    trendForm.year = 2026;
    trendForm.average_index = 94.5;
    trendForm.target_index = 96.0;
    trendForm.category_label = 'Tuntas Utama';
    trendForm.clearErrors();
};

const submitTrend = () => {
    if (trendForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingTrendId.value ? 'Tren SPM Diperbarui' : 'Tren SPM Ditambahkan',
                'Indeks pencapaian SPM tahunan berhasil disimpan.'
            );
            cancelEditTrend();
        },
        onError: () => notify.error('Gagal Menyimpan', 'Periksa kembali isian tren tahunan.'),
    };
    if (editingTrendId.value) {
        trendForm.put(`/admin/spm/tren/${editingTrendId.value}`, opts);
    } else {
        trendForm.post('/admin/spm/tren', opts);
    }
};

const deleteTrend = async (t: SpmTrendItem) => {
    const ok = await confirmAction({
        title: `Hapus Tren SPM Tahun ${t.year}?`,
        text: 'Data indeks tahunan ini akan dihapus dari grafik progres SPM.',
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/spm/tren/${t.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `Tren SPM tahun ${t.year} berhasil dihapus.`);
            if (editingTrendId.value === t.id) cancelEditTrend();
        },
    });
};

// --- TAB 3: GALERI VIDEO YOUTUBE & FOTO KEGIATAN SPM ---
const editingMediaId = ref<string | null>(null);
const togglingMediaId = ref<string | null>(null);
const mediaPreview = ref<string | null>(null);
const mediaFileInput = ref<HTMLInputElement | null>(null);

const mediaForm = useForm({
    media_type: 'photo',
    sector_code: 'umum',
    title: '',
    caption: '',
    youtube_url: '',
    sort_order: 1,
    is_active: true,
    image_file: null as File | null,
});

const onSelectMediaFile = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    mediaForm.image_file = file;
    mediaPreview.value = URL.createObjectURL(file);
};

const startEditMedia = (m: SpmMediaItem) => {
    editingMediaId.value = m.id;
    mediaForm.media_type = m.media_type;
    mediaForm.sector_code = m.sector_code || 'umum';
    mediaForm.title = m.title;
    mediaForm.caption = m.caption ?? '';
    mediaForm.youtube_url = m.youtube_url ?? '';
    mediaForm.sort_order = m.sort_order;
    mediaForm.is_active = m.is_active;
    mediaForm.image_file = null;
    mediaPreview.value = m.image_path;
    if (mediaFileInput.value) mediaFileInput.value.value = '';
    mediaForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditMedia = () => {
    editingMediaId.value = null;
    mediaForm.reset();
    mediaForm.media_type = 'photo';
    mediaForm.sector_code = 'umum';
    mediaForm.sort_order = 1;
    mediaForm.is_active = true;
    mediaForm.image_file = null;
    mediaPreview.value = null;
    if (mediaFileInput.value) mediaFileInput.value.value = '';
    mediaForm.clearErrors();
};

const submitMedia = () => {
    if (mediaForm.processing) return;
    const url = editingMediaId.value ? `/admin/spm/media/${editingMediaId.value}` : '/admin/spm/media';
    mediaForm.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingMediaId.value ? 'Media SPM Diperbarui' : 'Media SPM Ditambahkan',
                'Item galeri foto/video kegiatan SPM berhasil disimpan.'
            );
            cancelEditMedia();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali tautan YouTube atau file foto.');
        },
    });
};

const toggleMedia = (m: SpmMediaItem) => {
    if (togglingMediaId.value) return;
    togglingMediaId.value = m.id;
    router.patch(
        `/admin/spm/media/${m.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Media Diperbarui', `"${m.title}" diperbarui.`),
            onFinish: () => {
                togglingMediaId.value = null;
            },
        }
    );
};

const deleteMedia = async (m: SpmMediaItem) => {
    const ok = await confirmAction({
        title: 'Hapus Item Galeri SPM?',
        text: `"${m.title}" akan dihapus dari Galeri Foto & Video SPM.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/spm/media/${m.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Media Dihapus', `"${m.title}" berhasil dihapus.`);
            if (editingMediaId.value === m.id) cancelEditMedia();
        },
    });
};
</script>

<template>
    <Head title="Standar Pelayanan Minimal (SPM) - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Standar Pelayanan Minimal (SPM)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Standar Pelayanan Minimal (SPM) Kabupaten Pringsewu
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Perbarui capaian 6 Bidang Pelayanan Dasar (Mutu &amp; Penerima Layanan) serta tren Indeks Pencapaian SPM tahunan.
                    </p>
                </div>
                <a
                    href="/spm"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <ClipboardCheck class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'sectors'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'sectors'"
                >
                    <ClipboardCheck class="w-4 h-4" />
                    <span>6 Bidang Pelayanan Dasar ({{ sectors.length }})</span>
                </button>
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
                    <BarChart3 class="w-4 h-4" />
                    <span>Tren Indeks SPM Tahunan ({{ trends.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'media'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'media'"
                >
                    <PlayCircle class="w-4 h-4" />
                    <span>Galeri Video YouTube &amp; Foto ({{ media.length }})</span>
                </button>
            </div>

            <!-- TAB 1: 6 BIDANG SPM -->
            <div v-if="activeTab === 'sectors'" class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingSectorId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingSectorId ? 'Ubah Capaian Bidang SPM' : 'Tambah Bidang Pelayanan Dasar SPM' }}</span>
                        </h3>
                        <button v-if="editingSectorId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEditSector">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitSector" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kode Bidang *</label>
                            <select v-model="sectorForm.sector_code" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="c in codeOptions" :key="c.value" :value="c.value">{{ c.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama Bidang Pelayanan Dasar *</label>
                            <input v-model="sectorForm.title" type="text" required placeholder="Bidang Pendidikan" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Warna Aksen</label>
                            <div class="flex items-center gap-2">
                                <input v-model="sectorForm.accent_color" type="color" class="h-8 w-10 rounded-xs border border-slate-300 cursor-pointer" />
                                <input v-model="sectorForm.accent_color" type="text" class="w-full px-2 py-1.5 rounded-md border border-slate-300 text-[11px] font-mono outline-none" />
                            </div>
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Capaian (%)</label>
                            <input v-model.number="sectorForm.achieved_percent" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Target (%)</label>
                            <input v-model.number="sectorForm.target_percent" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Mutu (%)</label>
                            <input v-model.number="sectorForm.mutu_percent" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Penerima (%)</label>
                            <input v-model.number="sectorForm.penerima_percent" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun</label>
                            <input v-model.number="sectorForm.data_year" type="number" min="2015" max="2045" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                            <input v-model.number="sectorForm.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Perangkat Daerah Pengampu</label>
                            <input v-model="sectorForm.lead_opd" type="text" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan Urusan Wajib *</label>
                            <textarea v-model="sectorForm.summary" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Pelayanan Dasar (pisahkan dengan titik koma `;`)</label>
                            <textarea v-model="sectorForm.service_types" rows="2" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="sectorForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan di halaman publik /spm</span>
                            </label>
                            <button type="submit" :disabled="sectorForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="sectorForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingSectorId ? 'Simpan Perubahan' : 'Tambah Bidang' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul class="divide-y divide-slate-100">
                        <li v-for="s in sectors" :key="s.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase" :style="{ backgroundColor: s.accent_color || '#024425' }">
                                        {{ s.achieved_percent }}% / Target {{ s.target_percent }}%
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                        Mutu {{ s.mutu_percent }}% • Penerima {{ s.penerima_percent }}%
                                    </span>
                                    <span :class="[s.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                        <CheckCircle2 v-if="s.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ s.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ s.title }}</h4>
                                <p class="text-[11px] text-slate-500 line-clamp-1">{{ s.lead_opd }} — {{ s.summary }}</p>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button type="button" :disabled="togglingSectorId === s.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="toggleSector(s)">
                                    {{ s.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEditSector(s)">
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteSector(s)">
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>
            </div>

            <!-- TAB 2: TREN INDEKS SPM TAHUNAN -->
            <div v-else-if="activeTab === 'trends'" class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingTrendId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingTrendId ? `Ubah Indeks SPM Tahun ${trendForm.year}` : 'Tambah Tren Indeks Pencapaian SPM Tahunan' }}</span>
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
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Indeks Rata-rata (%)</label>
                            <input v-model.number="trendForm.average_index" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Target (%)</label>
                            <input v-model.number="trendForm.target_index" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Predikat Tuntas *</label>
                            <select v-model="trendForm.category_label" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="Tuntas Paripurna">Tuntas Paripurna</option>
                                <option value="Tuntas Utama">Tuntas Utama</option>
                                <option value="Tuntas Madya">Tuntas Madya</option>
                                <option value="Tuntas Muda">Tuntas Muda</option>
                            </select>
                        </div>
                        <div class="md:col-span-9">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Catatan Evaluasi</label>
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
                                    <th class="px-4 py-3 text-right">Indeks SPM</th>
                                    <th class="px-4 py-3 text-right">Target</th>
                                    <th class="px-4 py-3">Predikat</th>
                                    <th class="px-4 py-3">Catatan</th>
                                    <th class="px-4 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100 text-xs">
                                <tr v-for="t in trends" :key="t.id" class="hover:bg-slate-50/70">
                                    <td class="px-4 py-3 font-extrabold text-[#024425] tabular-nums">{{ t.year }}</td>
                                    <td class="px-4 py-3 text-right font-extrabold text-slate-900 tabular-nums">{{ t.average_index }}%</td>
                                    <td class="px-4 py-3 text-right text-slate-600 tabular-nums">{{ t.target_index }}%</td>
                                    <td class="px-4 py-3 font-bold text-[#006c3a]">{{ t.category_label }}</td>
                                    <td class="px-4 py-3 text-[11px] text-slate-500">{{ t.notes || '—' }}</td>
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

            <!-- TAB 3: GALERI VIDEO YOUTUBE & FOTO KEGIATAN SPM -->
            <div v-else class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingMediaId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingMediaId ? 'Ubah Item Galeri SPM' : 'Tambah Foto atau Video YouTube Kegiatan SPM' }}</span>
                        </h3>
                        <button v-if="editingMediaId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEditMedia">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitMedia" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Media *</label>
                            <select v-model="mediaForm.media_type" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="photo">Foto Dokumentasi</option>
                                <option value="video">Video YouTube</option>
                            </select>
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Bidang SPM</label>
                            <select v-model="mediaForm.sector_code" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="umum">Umum / Lintas Bidang</option>
                                <option v-for="c in codeOptions" :key="c.value" :value="c.value">{{ c.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Dokumentasi *</label>
                            <input v-model="mediaForm.title" type="text" required placeholder="Contoh: Rapat Evaluasi Penerapan SPM..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div v-if="mediaForm.media_type === 'video'" class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tautan Video YouTube *</label>
                            <input v-model="mediaForm.youtube_url" type="url" required placeholder="https://www.youtube.com/watch?v=..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div v-else class="md:col-span-12 flex items-center gap-3">
                            <div class="w-28 aspect-[16/10] rounded-sm border border-dashed border-slate-300 bg-slate-50 overflow-hidden flex items-center justify-center shrink-0">
                                <img v-if="mediaPreview" :src="mediaPreview" alt="Preview" class="w-full h-full object-cover" />
                                <ImageIcon v-else class="w-5 h-5 text-slate-400" />
                            </div>
                            <div class="space-y-1">
                                <label for="spm_media_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors">
                                    <Upload class="w-3.5 h-3.5" />
                                    <span>{{ mediaPreview ? 'Ganti Foto' : 'Unggah Foto (JPG/PNG/WebP, Maks 4 MB)' }}</span>
                                </label>
                                <input id="spm_media_upload" ref="mediaFileInput" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectMediaFile" />
                            </div>
                        </div>

                        <div class="md:col-span-10">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Keterangan Singkat</label>
                            <input v-model="mediaForm.caption" type="text" placeholder="Deskripsi singkat kegiatan SPM..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                            <input v-model.number="mediaForm.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="mediaForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan di Galeri Publik /spm</span>
                            </label>
                            <button type="submit" :disabled="mediaForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="mediaForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingMediaId ? 'Simpan Perubahan' : 'Simpan ke Galeri' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul class="divide-y divide-slate-100">
                        <li v-for="m in media" :key="m.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="flex items-start gap-3 min-w-0">
                                <div v-if="m.media_type === 'photo' && m.image_path" class="w-16 h-11 rounded-xs bg-slate-100 border border-slate-200 overflow-hidden shrink-0 hidden sm:block">
                                    <img :src="m.image_path" :alt="m.title" class="w-full h-full object-cover" />
                                </div>
                                <div class="space-y-1 min-w-0">
                                    <div class="flex flex-wrap items-center gap-1.5">
                                        <span :class="[m.media_type === 'video' ? 'bg-rose-700' : 'bg-[#024425]', 'px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase']">
                                            {{ m.media_type === 'video' ? 'YouTube' : 'Foto' }}
                                        </span>
                                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold uppercase">{{ m.sector_code }}</span>
                                        <span :class="[m.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                            <CheckCircle2 v-if="m.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                            <PauseCircle v-else class="w-2.5 h-2.5" />
                                            <span>{{ m.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                        </span>
                                    </div>
                                    <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ m.title }}</h4>
                                    <p v-if="m.caption" class="text-[11px] text-slate-500 line-clamp-1">{{ m.caption }}</p>
                                </div>
                            </div>

                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button type="button" :disabled="togglingMediaId === m.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="toggleMedia(m)">
                                    {{ m.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEditMedia(m)">
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteMedia(m)">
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

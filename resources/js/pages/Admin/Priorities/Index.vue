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
    Compass,
    ExternalLink,
    Upload,
    Image as ImageIcon,
    Layers,
    Target,
} from 'lucide-vue-next';

interface PriorityItem {
    id: string;
    kind: string;
    code: string;
    title: string;
    summary: string;
    details: string;
    image_path: string | null;
    icon_key: string;
    period_label: string;
    target_outcome: string | null;
    lead_opd: string | null;
    progress_percent: number;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    items: PriorityItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Prioritas Daerah' },
];

const togglingId = ref<string | null>(null);
const filterKind = ref<'all' | 'program' | 'strategi'>('all');

const programsCount = computed(() => props.items.filter((i) => i.kind === 'program').length);
const strategiesCount = computed(() => props.items.filter((i) => i.kind === 'strategi').length);

const filteredItems = computed(() => {
    if (filterKind.value === 'all') return props.items;
    return props.items.filter((i) => i.kind === filterKind.value);
});

// ==========================================
// FORM KIRI: PROGRAM PRIORITAS DAERAH
// ==========================================
const editingProgramId = ref<string | null>(null);
const previewImage = ref<string | null>(null);
const fileInputRef = ref<HTMLInputElement | null>(null);

const programForm = useForm({
    kind: 'program',
    code: 'PR-05',
    title: '',
    summary: '',
    details: '',
    icon_key: 'building',
    period_label: 'RPJMD 2025–2029',
    target_outcome: '',
    lead_opd: '',
    progress_percent: 80,
    sort_order: 5,
    is_active: true,
    image_file: null as File | null,
});

const handleImageSelect = (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.error('Format Ditolak', 'Gunakan gambar JPG, PNG, atau WebP.');
        input.value = '';
        return;
    }
    if (file.size > 4 * 1024 * 1024) {
        notify.error('Ukuran Terlalu Besar', 'Ukuran gambar maksimal 4 MB.');
        input.value = '';
        return;
    }
    programForm.image_file = file;
    previewImage.value = URL.createObjectURL(file);
};

const startEditProgram = (item: PriorityItem) => {
    editingProgramId.value = item.id;
    programForm.kind = 'program';
    programForm.code = item.code;
    programForm.title = item.title;
    programForm.summary = item.summary;
    programForm.details = item.details;
    programForm.icon_key = item.icon_key;
    programForm.period_label = item.period_label;
    programForm.target_outcome = item.target_outcome ?? '';
    programForm.lead_opd = item.lead_opd ?? '';
    programForm.progress_percent = item.progress_percent;
    programForm.sort_order = item.sort_order;
    programForm.is_active = item.is_active;
    programForm.image_file = null;
    previewImage.value = item.image_path;
    if (fileInputRef.value) fileInputRef.value.value = '';
    programForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditProgram = () => {
    editingProgramId.value = null;
    programForm.reset();
    programForm.kind = 'program';
    programForm.code = `PR-0${programsCount.value + 1}`;
    programForm.icon_key = 'building';
    programForm.period_label = 'RPJMD 2025–2029';
    programForm.progress_percent = 80;
    programForm.sort_order = programsCount.value + 1;
    programForm.is_active = true;
    programForm.image_file = null;
    previewImage.value = null;
    if (fileInputRef.value) fileInputRef.value.value = '';
    programForm.clearErrors();
};

const submitProgram = () => {
    if (programForm.processing) return;
    programForm.kind = 'program';
    const url = editingProgramId.value
        ? `/admin/prioritas-daerah/${editingProgramId.value}`
        : '/admin/prioritas-daerah';

    programForm.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingProgramId.value ? 'Program Prioritas Diperbarui' : 'Program Prioritas Ditambahkan',
                'Data program prioritas daerah berhasil disimpan ke MariaDB.'
            );
            cancelEditProgram();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan Program', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    });
};

// ==========================================
// FORM KANAN: STRATEGI PEMBANGUNAN DAERAH
// ==========================================
const editingStrategyId = ref<string | null>(null);

const strategyForm = useForm({
    kind: 'strategi',
    code: '05',
    title: '',
    summary: '',
    details: '',
    icon_key: 'shield',
    period_label: 'RPJMD 2025–2029',
    target_outcome: '',
    lead_opd: 'Bidang PPE BAPPERIDA',
    progress_percent: 85,
    sort_order: 5,
    is_active: true,
});

const startEditStrategy = (item: PriorityItem) => {
    editingStrategyId.value = item.id;
    strategyForm.kind = 'strategi';
    strategyForm.code = item.code;
    strategyForm.title = item.title;
    strategyForm.summary = item.summary;
    strategyForm.details = item.details;
    strategyForm.icon_key = item.icon_key;
    strategyForm.period_label = item.period_label;
    strategyForm.target_outcome = item.target_outcome ?? '';
    strategyForm.lead_opd = item.lead_opd ?? '';
    strategyForm.progress_percent = item.progress_percent;
    strategyForm.sort_order = item.sort_order;
    strategyForm.is_active = item.is_active;
    strategyForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditStrategy = () => {
    editingStrategyId.value = null;
    strategyForm.reset();
    strategyForm.kind = 'strategi';
    strategyForm.code = `0${strategiesCount.value + 1}`;
    strategyForm.icon_key = 'shield';
    strategyForm.period_label = 'RPJMD 2025–2029';
    strategyForm.lead_opd = 'Bidang PPE BAPPERIDA';
    strategyForm.progress_percent = 85;
    strategyForm.sort_order = strategiesCount.value + 1;
    strategyForm.is_active = true;
    strategyForm.clearErrors();
};

const submitStrategy = () => {
    if (strategyForm.processing) return;
    strategyForm.kind = 'strategi';
    const url = editingStrategyId.value
        ? `/admin/prioritas-daerah/${editingStrategyId.value}`
        : '/admin/prioritas-daerah';

    strategyForm.post(url, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingStrategyId.value ? 'Strategi Diperbarui' : 'Strategi Ditambahkan',
                'Pilar strategi pembangunan daerah berhasil disimpan ke MariaDB.'
            );
            cancelEditStrategy();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan Strategi', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    });
};

// ==========================================
// AKSI DAFTAR (EDIT ROUTE, TOGGLE, DELETE)
// ==========================================
const startEditItem = (item: PriorityItem) => {
    if (item.kind === 'strategi') {
        startEditStrategy(item);
    } else {
        startEditProgram(item);
    }
};

const handleToggle = (item: PriorityItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;
    router.patch(
        `/admin/prioritas-daerah/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `"${item.title}" diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (item: PriorityItem) => {
    const ok = await confirmAction({
        title: 'Hapus Prioritas Daerah?',
        text: `"${item.title}" akan dihapus dari halaman Prioritas Daerah.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/prioritas-daerah/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', 'Item prioritas daerah berhasil dihapus.');
            if (editingProgramId.value === item.id) cancelEditProgram();
            if (editingStrategyId.value === item.id) cancelEditStrategy();
        },
    });
};
</script>

<template>
    <Head title="Prioritas Daerah - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Prioritas Daerah" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Program &amp; Strategi Prioritas Daerah
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Formulir dipisahkan agar mudah dikelola: <strong>Program Prioritas</strong> di sisi kiri dan <strong>Strategi Pembangunan</strong> di sisi kanan.
                    </p>
                </div>
                <a
                    href="/prioritas-daerah"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Compass class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- SPLIT 2 COLUMNS: KIRI (PROGRAM PRIORITAS) & KANAN (STRATEGI PEMBANGUNAN) -->
            <div class="grid grid-cols-1 xl:grid-cols-2 gap-6 items-start">
                <!-- PANEL KIRI: FORM PROGRAM PRIORITAS DAERAH -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 bg-[#024425] text-white flex items-center justify-between">
                        <h3 class="text-sm font-bold flex items-center gap-2">
                            <Pencil v-if="editingProgramId" class="w-4 h-4 text-emerald-300" />
                            <Target v-else class="w-4 h-4 text-emerald-300" />
                            <span>{{ editingProgramId ? 'Ubah Program Prioritas' : 'Tambah Program Prioritas Baru' }}</span>
                        </h3>
                        <button
                            v-if="editingProgramId"
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-emerald-200 hover:text-white cursor-pointer"
                            @click="cancelEditProgram"
                        >
                            <X class="w-3.5 h-3.5" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitProgram" class="p-5 space-y-4">
                        <div class="grid grid-cols-1 sm:grid-cols-12 gap-3.5">
                            <div class="sm:col-span-3">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Kode *</label>
                                <input v-model="programForm.code" type="text" required placeholder="PR-01" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold uppercase outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="sm:col-span-5">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Periode Dokumen</label>
                                <input v-model="programForm.period_label" type="text" placeholder="RPJMD 2025–2029" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="sm:col-span-4">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Ikon Program</label>
                                <select v-model="programForm.icon_key" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                    <option value="graduation">Pendidikan &amp; Kesehatan</option>
                                    <option value="store">UMKM &amp; Ekonomi</option>
                                    <option value="building">Infrastruktur &amp; Wilayah</option>
                                    <option value="shield">Tata Kelola &amp; Inovasi</option>
                                    <option value="leaf">Lingkungan &amp; Pertanian</option>
                                    <option value="sparkles">Riset &amp; Unggulan</option>
                                </select>
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Program Prioritas *</label>
                            <input v-model="programForm.title" type="text" required placeholder="Contoh: Peningkatan Layanan Pendidikan dan Kesehatan" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs sm:text-sm font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <!-- Foto Ilustrasi Program (1 Field Rapi) -->
                        <div class="p-3.5 rounded-md border border-slate-200 bg-slate-50/70 space-y-2">
                            <label class="block text-xs font-bold text-slate-700">
                                Foto Ilustrasi Program (Opsional — JPG/PNG/WebP, Maks 4 MB)
                            </label>
                            <div class="flex flex-col sm:flex-row sm:items-center gap-3.5">
                                <div class="w-36 aspect-[16/9] rounded-sm border border-dashed border-slate-300 bg-white overflow-hidden flex items-center justify-center shrink-0">
                                    <img
                                        v-if="previewImage"
                                        :src="previewImage"
                                        alt="Pratinjau Ilustrasi"
                                        class="w-full h-full object-cover"
                                    />
                                    <ImageIcon v-else class="w-5 h-5 text-slate-400" />
                                </div>
                                <div class="space-y-1">
                                    <label
                                        for="priority_program_img"
                                        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm border border-emerald-300 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white text-xs font-bold transition-colors cursor-pointer"
                                    >
                                        <Upload class="w-3.5 h-3.5" />
                                        <span>{{ previewImage ? 'Ganti Gambar' : 'Unggah Gambar' }}</span>
                                    </label>
                                    <input
                                        id="priority_program_img"
                                        ref="fileInputRef"
                                        type="file"
                                        accept="image/jpeg,image/png,image/webp"
                                        class="hidden"
                                        @change="handleImageSelect"
                                    />
                                    <p class="text-[11px] text-slate-400">Rasio lanskap 16:9 disarankan.</p>
                                </div>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Target Kinerja Utama</label>
                                <input v-model="programForm.target_outcome" type="text" placeholder="IPM > 73,50 & Stunting < 12%" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">OPD Pengampu</label>
                                <input v-model="programForm.lead_opd" type="text" placeholder="Dinas Pendidikan, Dinkes, BAPPERIDA" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan Singkat *</label>
                            <textarea v-model="programForm.summary" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Uraian Detail Program *</label>
                            <textarea v-model="programForm.details" rows="3" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="grid grid-cols-2 sm:grid-cols-12 gap-3 items-end pt-1">
                            <div class="sm:col-span-3">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Progres (%)</label>
                                <input v-model.number="programForm.progress_percent" type="number" min="0" max="100" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="sm:col-span-3">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                                <input v-model.number="programForm.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="col-span-2 sm:col-span-6 flex items-center justify-between gap-2">
                                <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                    <input v-model="programForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span>Aktif</span>
                                </label>
                                <button
                                    type="submit"
                                    :disabled="programForm.processing"
                                    class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                                >
                                    <Loader2 v-if="programForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                    <Save v-else class="w-3.5 h-3.5" />
                                    <span>{{ editingProgramId ? 'Simpan Program' : 'Tambah Program' }}</span>
                                </button>
                            </div>
                        </div>
                    </form>
                </section>

                <!-- PANEL KANAN: FORM STRATEGI PEMBANGUNAN DAERAH -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 bg-[#006c3a] text-white flex items-center justify-between">
                        <h3 class="text-sm font-bold flex items-center gap-2">
                            <Pencil v-if="editingStrategyId" class="w-4 h-4 text-emerald-200" />
                            <Layers v-else class="w-4 h-4 text-emerald-200" />
                            <span>{{ editingStrategyId ? 'Ubah Strategi Pembangunan' : 'Tambah Strategi Pembangunan Baru' }}</span>
                        </h3>
                        <button
                            v-if="editingStrategyId"
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-emerald-100 hover:text-white cursor-pointer"
                            @click="cancelEditStrategy"
                        >
                            <X class="w-3.5 h-3.5" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitStrategy" class="p-5 space-y-4">
                        <div class="grid grid-cols-1 sm:grid-cols-12 gap-3.5">
                            <div class="sm:col-span-3">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Nomor *</label>
                                <input v-model="strategyForm.code" type="text" required placeholder="01" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold uppercase outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="sm:col-span-5">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Periode Dokumen</label>
                                <input v-model="strategyForm.period_label" type="text" placeholder="RPJMD 2025–2029" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="sm:col-span-4">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Badge Pilar</label>
                                <input v-model="strategyForm.target_outcome" type="text" placeholder="SDM Unggul & Sehat" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Strategi Pembangunan *</label>
                            <input v-model="strategyForm.title" type="text" required placeholder="Contoh: Pengembangan SDM Berkualitas & Berdaya Saing" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs sm:text-sm font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Bidang / Unit Pengampu</label>
                            <input v-model="strategyForm.lead_opd" type="text" placeholder="Contoh: Bidang PPM BAPPERIDA" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan Strategi *</label>
                            <textarea v-model="strategyForm.summary" rows="3" required placeholder="Ringkasan pilar strategi yang tampil pada kartu 4 kolom..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Uraian Detail Strategi *</label>
                            <textarea v-model="strategyForm.details" rows="4" required placeholder="Penjelasan langkah operasional strategi pembangunan..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="grid grid-cols-2 sm:grid-cols-12 gap-3 items-end pt-1">
                            <div class="sm:col-span-3">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Progres (%)</label>
                                <input v-model.number="strategyForm.progress_percent" type="number" min="0" max="100" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="sm:col-span-3">
                                <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                                <input v-model.number="strategyForm.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="col-span-2 sm:col-span-6 flex items-center justify-between gap-2">
                                <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                    <input v-model="strategyForm.is_active" type="checkbox" class="w-4 h-4 accent-[#006c3a]" />
                                    <span>Aktif</span>
                                </label>
                                <button
                                    type="submit"
                                    :disabled="strategyForm.processing"
                                    class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#006c3a] hover:bg-[#024425] text-white text-xs font-bold cursor-pointer"
                                >
                                    <Loader2 v-if="strategyForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                    <Plus v-else-if="!editingStrategyId" class="w-3.5 h-3.5" />
                                    <Save v-else class="w-3.5 h-3.5" />
                                    <span>{{ editingStrategyId ? 'Simpan Strategi' : 'Tambah Strategi' }}</span>
                                </button>
                            </div>
                        </div>
                    </form>
                </section>
            </div>

            <!-- DAFTAR PROGRAM & STRATEGI -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-3">
                    <div class="flex flex-wrap items-center gap-1.5">
                        <button
                            type="button"
                            :class="[
                                filterKind === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-600',
                                'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="filterKind = 'all'"
                        >
                            Semua ({{ items.length }})
                        </button>
                        <button
                            type="button"
                            :class="[
                                filterKind === 'program' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-600',
                                'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="filterKind = 'program'"
                        >
                            Program Prioritas ({{ programsCount }})
                        </button>
                        <button
                            type="button"
                            :class="[
                                filterKind === 'strategi' ? 'bg-[#006c3a] text-white' : 'bg-slate-100 text-slate-600',
                                'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="filterKind = 'strategi'"
                        >
                            Strategi Pembangunan ({{ strategiesCount }})
                        </button>
                    </div>
                </div>

                <ul class="divide-y divide-slate-100">
                    <li
                        v-for="item in filteredItems"
                        :key="item.id"
                        :class="[
                            editingProgramId === item.id || editingStrategyId === item.id
                                ? 'bg-emerald-50/50'
                                : 'hover:bg-slate-50/70',
                            'px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3',
                        ]"
                    >
                        <div class="flex items-start gap-3 min-w-0">
                            <div
                                v-if="item.kind === 'program' && item.image_path"
                                class="w-16 h-11 rounded-xs bg-slate-100 border border-slate-200 overflow-hidden shrink-0 hidden sm:block"
                            >
                                <img :src="item.image_path" :alt="item.title" class="w-full h-full object-cover" />
                            </div>
                            <div class="min-w-0 space-y-1">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span
                                        :class="[
                                            item.kind === 'strategi' ? 'bg-[#006c3a]' : 'bg-[#024425]',
                                            'px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase',
                                        ]"
                                    >
                                        {{ item.kind === 'strategi' ? 'Strategi' : 'Program' }}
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
                                    <span class="text-[11px] text-slate-400">Progres {{ item.progress_percent }}%</span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ item.title }}</h4>
                                <p class="text-[11px] text-slate-500 line-clamp-1">{{ item.summary }}</p>
                            </div>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button
                                type="button"
                                :disabled="togglingId === item.id"
                                class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                @click="handleToggle(item)"
                            >
                                {{ item.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                            </button>
                            <button
                                type="button"
                                title="Ubah"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                @click="startEditItem(item)"
                            >
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button
                                type="button"
                                title="Hapus"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                @click="handleDelete(item)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>

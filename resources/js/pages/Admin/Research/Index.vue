<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    FlaskConical,
    Send,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
    Upload,
    FileText,
    Image as ImageIcon,
    Power,
    Download,
} from 'lucide-vue-next';

interface ResearchItem {
    id: string;
    item_type: string;
    category: string;
    title: string;
    author_or_opd: string;
    year: number;
    status_label: string;
    summary: string;
    image_path: string | null;
    pdf_path: string | null;
    download_count: number;
    sort_order: number;
    is_active: boolean;
}

interface InnovationSubmissionItem {
    id: string;
    applicant_name: string;
    applicant_type: string;
    institution: string;
    email: string;
    phone: string;
    submission_type: string;
    title: string;
    sector: string;
    summary: string;
    proposal_pdf_path: string | null;
    status: string;
    admin_notes: string | null;
    created_at: string;
}

interface Props {
    items: ResearchItem[];
    submissions: InnovationSubmissionItem[];
    showInnovationSubmission: boolean;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Riset & Inovasi (RIDA)' },
];

const activeTab = ref<'items' | 'submissions'>('items');
const togglingFeature = ref(false);

const toggleSubmissionFeature = () => {
    if (togglingFeature.value) return;
    togglingFeature.value = true;
    router.patch(
        '/admin/riset-dan-inovasi/pengajuan/toggle',
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.success(
                    'Status Pengajuan Diperbarui',
                    props.showInnovationSubmission
                        ? 'Formulir Pengajuan Riset & Lomba Inovasi kini AKTIF di halaman publik.'
                        : 'Formulir Pengajuan Riset & Lomba Inovasi kini NONAKTIF (disembunyikan).'
                );
            },
            onFinish: () => {
                togglingFeature.value = false;
            },
        }
    );
};

// --- TAB 1: KONTEN RISET, LAYANAN, KOMPETISI & LAPORAN PDF ---
const typeFilter = ref<string>('all');
const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const imagePreview = ref<string | null>(null);
const pdfName = ref<string | null>(null);
const imageInput = ref<HTMLInputElement | null>(null);
const pdfInput = ref<HTMLInputElement | null>(null);

const typeOptions = [
    { value: 'hasil_penelitian', label: 'Hasil Penelitian' },
    { value: 'layanan_inovasi', label: 'Layanan Inovasi' },
    { value: 'hibah_kompetisi', label: 'Hibah & Kompetisi' },
    { value: 'laporan_riset', label: 'Laporan Riset (PDF)' },
];

const typeLabel = (t: string) => typeOptions.find((o) => o.value === t)?.label ?? t;

const filteredItems = computed(() => {
    if (typeFilter.value === 'all') return props.items;
    return props.items.filter((i) => i.item_type === typeFilter.value);
});

const form = useForm({
    item_type: 'hasil_penelitian',
    category: 'Pertanian & Ketahanan Pangan',
    title: '',
    author_or_opd: 'Bidang RIDA BAPPERIDA Pringsewu',
    year: 2025,
    status_label: 'Terpublikasi',
    summary: '',
    sort_order: 1,
    is_active: true,
    image_file: null as File | null,
    pdf_file: null as File | null,
});

const onSelectImage = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.image_file = file;
    imagePreview.value = URL.createObjectURL(file);
};

const onSelectPdf = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.pdf_file = file;
    pdfName.value = file.name;
};

const startEdit = (item: ResearchItem) => {
    editingId.value = item.id;
    form.item_type = item.item_type;
    form.category = item.category;
    form.title = item.title;
    form.author_or_opd = item.author_or_opd;
    form.year = item.year;
    form.status_label = item.status_label;
    form.summary = item.summary;
    form.sort_order = item.sort_order;
    form.is_active = item.is_active;
    form.image_file = null;
    form.pdf_file = null;
    imagePreview.value = item.image_path;
    pdfName.value = item.pdf_path ? 'PDF sudah terunggah (unggah baru untuk mengganti)' : null;
    if (imageInput.value) imageInput.value.value = '';
    if (pdfInput.value) pdfInput.value.value = '';
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.item_type = 'hasil_penelitian';
    form.category = 'Pertanian & Ketahanan Pangan';
    form.author_or_opd = 'Bidang RIDA BAPPERIDA Pringsewu';
    form.year = 2025;
    form.status_label = 'Terpublikasi';
    form.is_active = true;
    form.image_file = null;
    form.pdf_file = null;
    imagePreview.value = null;
    pdfName.value = null;
    if (imageInput.value) imageInput.value.value = '';
    if (pdfInput.value) pdfInput.value.value = '';
    form.clearErrors();
};

const submitItem = () => {
    if (form.processing) return;
    const url = editingId.value ? `/admin/riset-dan-inovasi/item/${editingId.value}` : '/admin/riset-dan-inovasi/item';
    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Konten RIDA Diperbarui' : 'Konten RIDA Ditambahkan',
                'Data riset/inovasi beserta lampiran berhasil disimpan.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian & file PDF/gambar.');
        },
    });
};

const toggleItem = (item: ResearchItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;
    router.patch(
        `/admin/riset-dan-inovasi/item/${item.id}/toggle`,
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

const deleteItem = async (item: ResearchItem) => {
    const ok = await confirmAction({
        title: 'Hapus Konten Riset & Inovasi?',
        text: `"${item.title}" akan dihapus dari halaman publik /riset-dan-inovasi.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/riset-dan-inovasi/item/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `"${item.title}" berhasil dihapus.`);
            if (editingId.value === item.id) cancelEdit();
        },
    });
};

// --- TAB 2: REVIEW PENGAJUAN INOVASI & LOMBA MASYARAKAT ---
const reviewingSub = ref<InnovationSubmissionItem | null>(null);
const reviewForm = useForm({
    status: 'reviewed',
    admin_notes: '',
});

const statusBadge = (st: string) => {
    switch (st) {
        case 'approved':
            return { label: 'Disetujui / Juara', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' };
        case 'shortlisted':
            return { label: 'Finalis / Lolos Seleksi', cls: 'bg-sky-50 text-sky-900 border-sky-200' };
        case 'reviewed':
            return { label: 'Sedang Ditinjau', cls: 'bg-amber-50 text-amber-900 border-amber-200' };
        case 'rejected':
            return { label: 'Ditolak / Revisi', cls: 'bg-rose-50 text-rose-800 border-rose-200' };
        default:
            return { label: 'Menunggu Review', cls: 'bg-slate-100 text-slate-700 border-slate-200' };
    }
};

const openReview = (sub: InnovationSubmissionItem) => {
    reviewingSub.value = sub;
    reviewForm.status = sub.status;
    reviewForm.admin_notes = sub.admin_notes ?? '';
};

const submitReview = () => {
    if (!reviewingSub.value || reviewForm.processing) return;
    reviewForm.put(`/admin/riset-dan-inovasi/pengajuan/${reviewingSub.value.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Status Pengajuan Diperbarui', 'Hasil kurasi/seleksi berhasil disimpan.');
            reviewingSub.value = null;
        },
    });
};

const deleteSubmission = async (sub: InnovationSubmissionItem) => {
    const ok = await confirmAction({
        title: 'Hapus Pengajuan Inovasi?',
        text: `Usulan "${sub.title}" oleh ${sub.applicant_name} akan dihapus.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/riset-dan-inovasi/pengajuan/${sub.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Pengajuan Dihapus', 'Usulan berhasil dihapus.'),
    });
};
</script>

<template>
    <Head title="Riset & Inovasi (RIDA) - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Riset & Inovasi (RIDA)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Riset, Inovasi &amp; Kompetisi Daerah (RIDA)
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Kelola hasil penelitian (gambar &amp; PDF), layanan inovasi, hibah &amp; kompetisi, laporan riset, serta kurasi pengajuan inovasi masyarakat.
                    </p>
                </div>
                <a
                    href="/riset-dan-inovasi"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <FlaskConical class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Saklar Global Pengajuan Inovasi & Kompetisi Masyarakat -->
            <section class="bg-white rounded-md border border-emerald-200/90 shadow-2xs p-4 sm:p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                <div class="space-y-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Fitur Pengajuan Riset &amp; Lomba Inovasi Masyarakat
                        </span>
                        <span
                            :class="[
                                showInnovationSubmission
                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                    : 'bg-slate-100 text-slate-600 border-slate-200',
                                'px-2 py-0.5 rounded-xs border text-[10px] font-extrabold uppercase',
                            ]"
                        >
                            {{ showInnovationSubmission ? 'Aktif (Pendaftaran Dibuka)' : 'Nonaktif (Pendaftaran Ditutup)' }}
                        </span>
                    </div>
                    <p class="text-xs text-slate-600">
                        Aktifkan saat BAPPERIDA membuka pendaftaran lomba inovasi atau usulan riset masyarakat. Jika dinonaktifkan, formulir dan tombol pengajuan di <code>/riset-dan-inovasi</code> otomatis disembunyikan.
                    </p>
                </div>
                <button
                    type="button"
                    :disabled="togglingFeature"
                    :class="[
                        showInnovationSubmission
                            ? 'bg-rose-50 hover:bg-rose-600 text-rose-700 hover:text-white border-rose-200'
                            : 'bg-[#024425] hover:bg-[#006c3a] text-white border-[#024425]',
                        'inline-flex items-center gap-2 px-4 py-2.5 rounded-md border text-xs font-bold shrink-0 self-start sm:self-center cursor-pointer transition-colors',
                    ]"
                    @click="toggleSubmissionFeature"
                >
                    <Loader2 v-if="togglingFeature" class="w-3.5 h-3.5 animate-spin" />
                    <Power v-else class="w-3.5 h-3.5" />
                    <span>{{ showInnovationSubmission ? 'Nonaktifkan Pengajuan' : 'Aktifkan Pengajuan' }}</span>
                </button>
            </section>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'items'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'items'"
                >
                    <FlaskConical class="w-4 h-4" />
                    <span>Konten Riset, Layanan &amp; Laporan ({{ items.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'submissions'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'submissions'"
                >
                    <Send class="w-4 h-4" />
                    <span>Pengajuan Inovasi &amp; Lomba Masuk ({{ submissions.length }})</span>
                </button>
            </div>

            <!-- TAB 1: KONTEN RIDA -->
            <div v-if="activeTab === 'items'" class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingId ? 'Ubah Konten Riset & Inovasi' : 'Tambah Hasil Penelitian, Layanan, Kompetisi, atau Laporan PDF' }}</span>
                        </h3>
                        <button v-if="editingId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEdit">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitItem" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Konten *</label>
                            <select v-model="form.item_type" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="t in typeOptions" :key="t.value" :value="t.value">{{ t.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Bidang / Kategori</label>
                            <input v-model="form.category" type="text" placeholder="Pertanian / UMKM / IID..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul *</label>
                            <input v-model="form.title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Peneliti / OPD / Penyelenggara</label>
                            <input v-model="form.author_or_opd" type="text" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun</label>
                            <input v-model.number="form.year" type="number" min="2015" max="2045" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Status</label>
                            <select v-model="form.status_label" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="Terpublikasi">Terpublikasi</option>
                                <option value="Layanan Aktif">Layanan Aktif</option>
                                <option value="Dibuka">Dibuka</option>
                                <option value="Berjalan">Berjalan</option>
                                <option value="Selesai">Selesai</option>
                            </select>
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                            <input v-model.number="form.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan / Deskripsi *</label>
                            <textarea v-model="form.summary" rows="3" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <!-- Unggah Gambar Sampul -->
                        <div class="md:col-span-6 flex items-center gap-3 p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                            <div class="w-20 aspect-[16/10] rounded-xs border border-dashed border-slate-300 bg-white overflow-hidden flex items-center justify-center shrink-0">
                                <img v-if="imagePreview" :src="imagePreview" alt="Preview" class="w-full h-full object-cover" />
                                <ImageIcon v-else class="w-4 h-4 text-slate-400" />
                            </div>
                            <div class="space-y-1">
                                <span class="block text-[11px] font-bold text-slate-700">Gambar Sampul (Opsional, Maks 4 MB)</span>
                                <label for="rida_img_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-[11px] font-bold cursor-pointer transition-colors">
                                    <Upload class="w-3 h-3" />
                                    <span>{{ imagePreview ? 'Ganti Gambar' : 'Unggah Gambar' }}</span>
                                </label>
                                <input id="rida_img_upload" ref="imageInput" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectImage" />
                            </div>
                        </div>

                        <!-- Unggah File PDF -->
                        <div class="md:col-span-6 flex items-center gap-3 p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                            <div class="w-11 h-11 rounded-xs border border-slate-200 bg-white flex items-center justify-center shrink-0 text-[#024425]">
                                <FileText class="w-5 h-5" />
                            </div>
                            <div class="space-y-1 min-w-0">
                                <span class="block text-[11px] font-bold text-slate-700">Dokumen PDF (Opsional, Maks 10 MB)</span>
                                <label for="rida_pdf_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-[11px] font-bold cursor-pointer transition-colors">
                                    <Upload class="w-3 h-3" />
                                    <span>{{ pdfName ? 'Ganti File PDF' : 'Unggah File PDF' }}</span>
                                </label>
                                <input id="rida_pdf_upload" ref="pdfInput" type="file" accept="application/pdf,.pdf" class="hidden" @change="onSelectPdf" />
                                <p v-if="pdfName" class="text-[10px] text-[#006c3a] font-semibold truncate">{{ pdfName }}</p>
                            </div>
                        </div>

                        <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan di halaman publik /riset-dan-inovasi</span>
                            </label>
                            <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingId ? 'Simpan Perubahan' : 'Simpan Konten' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Daftar Konten RIDA ({{ filteredItems.length }})
                        </h3>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button type="button" :class="[typeFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="typeFilter = 'all'">
                                Semua ({{ items.length }})
                            </button>
                            <button v-for="t in typeOptions" :key="t.value" type="button" :class="[typeFilter === t.value ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="typeFilter = t.value">
                                {{ t.label }}
                            </button>
                        </div>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li v-for="item in filteredItems" :key="item.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="flex items-start gap-3 min-w-0">
                                <div v-if="item.image_path" class="w-16 h-11 rounded-xs bg-slate-100 border border-slate-200 overflow-hidden shrink-0 hidden sm:block">
                                    <img :src="item.image_path" :alt="item.title" class="w-full h-full object-cover" />
                                </div>
                                <div class="space-y-1 min-w-0">
                                    <div class="flex flex-wrap items-center gap-1.5">
                                        <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold uppercase">{{ typeLabel(item.item_type) }}</span>
                                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">{{ item.year }}</span>
                                        <a v-if="item.pdf_path" :href="item.pdf_path" target="_blank" class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-rose-50 text-rose-700 border border-rose-200 text-[10px] font-bold">
                                            <FileText class="w-2.5 h-2.5" /> PDF
                                        </a>
                                        <span :class="[item.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                            <CheckCircle2 v-if="item.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                            <PauseCircle v-else class="w-2.5 h-2.5" />
                                            <span>{{ item.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                        </span>
                                    </div>
                                    <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ item.title }}</h4>
                                    <p class="text-[11px] text-slate-500 line-clamp-1">{{ item.author_or_opd }} — {{ item.summary }}</p>
                                </div>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button type="button" :disabled="togglingId === item.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="toggleItem(item)">
                                    {{ item.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEdit(item)">
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteItem(item)">
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>
            </div>

            <!-- TAB 2: PENGAJUAN INOVASI & LOMBA MASUK -->
            <div v-else class="space-y-4">
                <section v-if="reviewingSub" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 space-y-4">
                    <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                        <h3 class="text-sm font-extrabold text-[#024425]">Review &amp; Seleksi Usulan: {{ reviewingSub.title }}</h3>
                        <button type="button" class="text-xs font-semibold text-slate-500 cursor-pointer" @click="reviewingSub = null">
                            <X class="w-4 h-4" />
                        </button>
                    </div>
                    <p class="text-xs text-slate-700 leading-relaxed whitespace-pre-line">{{ reviewingSub.summary }}</p>
                    <form @submit.prevent="submitReview" class="grid grid-cols-1 md:grid-cols-12 gap-3">
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Status Seleksi</label>
                            <select v-model="reviewForm.status" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold">
                                <option value="pending">Menunggu Review</option>
                                <option value="reviewed">Sedang Ditinjau</option>
                                <option value="shortlisted">Finalis / Lolos Seleksi</option>
                                <option value="approved">Disetujui / Juara</option>
                                <option value="rejected">Ditolak / Perlu Revisi</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Catatan Tim Kurasi / Juri</label>
                            <input v-model="reviewForm.admin_notes" type="text" placeholder="Catatan evaluasi internal..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs" />
                        </div>
                        <div class="md:col-span-2 flex items-end">
                            <button type="submit" :disabled="reviewForm.processing" class="w-full px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                Simpan
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul v-if="submissions.length > 0" class="divide-y divide-slate-100">
                        <li v-for="sub in submissions" :key="sub.id" class="px-5 py-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs border text-[10px] font-bold" :class="statusBadge(sub.status).cls">
                                        {{ statusBadge(sub.status).label }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold uppercase">{{ sub.submission_type }}</span>
                                    <span class="px-2 py-0.5 rounded-xs bg-emerald-50 text-[#024425] text-[10px] font-bold">{{ sub.sector }}</span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ sub.title }}</h4>
                                <p class="text-[11px] text-slate-600">
                                    <strong>{{ sub.applicant_name }}</strong> ({{ sub.applicant_type }}{{ sub.institution ? ` • ${sub.institution}` : '' }}) • {{ sub.email }} • {{ sub.phone }}
                                </p>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <a
                                    v-if="sub.proposal_pdf_path"
                                    :href="sub.proposal_pdf_path"
                                    target="_blank"
                                    class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs bg-rose-50 hover:bg-rose-600 text-rose-700 hover:text-white border border-rose-200 text-[11px] font-bold transition-colors"
                                >
                                    <Download class="w-3 h-3" /> Proposal PDF
                                </a>
                                <button type="button" class="px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold cursor-pointer" @click="openReview(sub)">
                                    Review
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteSubmission(sub)">
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                    <div v-else class="p-8 text-center text-xs text-slate-500">
                        Belum ada pengajuan riset atau pendaftaran kompetisi inovasi dari masyarakat.
                    </div>
                </section>
            </div>
        </div>
    </AdminLayout>
</template>

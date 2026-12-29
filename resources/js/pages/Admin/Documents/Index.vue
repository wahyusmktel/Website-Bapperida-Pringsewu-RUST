<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    FileText,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    ExternalLink,
    Upload,
    X,
    Eye,
    EyeOff,
    Search,
} from 'lucide-vue-next';

interface RegionalDocumentItem {
    id: string;
    category_slug: string;
    doc_type: string;
    title: string;
    slug: string;
    year: number;
    document_number: string;
    description: string;
    file_path: string | null;
    file_size_label: string;
    downloads_count: number;
    is_published: boolean;
}

interface Props {
    documents: RegionalDocumentItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Dokumen Daerah' },
];

const categoryFilter = ref('all');
const searchQuery = ref('');
const editingId = ref<string | null>(null);
const showForm = ref(false);
const pdfFileName = ref<string | null>(null);
const pdfInputRef = ref<HTMLInputElement | null>(null);

const categoryLabels: Record<string, string> = {
    perencanaan: 'Dokumen Perencanaan',
    kajian: 'Dokumen Kajian',
    analisis: 'Dokumen Analisis',
    'laporan-iid': 'Laporan IID',
    'laporan-idsd': 'Laporan IDSD',
    'laporan-ipkd': 'Laporan IPKD',
    'laporan-lakip': 'Laporan LAKIP',
};

const form = useForm({
    category_slug: 'perencanaan',
    doc_type: 'RKPD',
    title: '',
    year: 2026,
    document_number: '',
    description: '',
    file_size_label: '',
    external_url: '',
    is_published: true,
    pdf_file: null as File | null,
});

const filteredDocs = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.documents.filter((d) => {
        const mCat = categoryFilter.value === 'all' || d.category_slug === categoryFilter.value;
        const mQ =
            !q ||
            d.title.toLowerCase().includes(q) ||
            d.document_number.toLowerCase().includes(q) ||
            d.doc_type.toLowerCase().includes(q);
        return mCat && mQ;
    });
});

const openCreate = () => {
    editingId.value = null;
    form.reset();
    form.category_slug = 'perencanaan';
    form.doc_type = 'RKPD';
    form.year = 2026;
    form.is_published = true;
    pdfFileName.value = null;
    if (pdfInputRef.value) pdfInputRef.value.value = '';
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const openEdit = (item: RegionalDocumentItem) => {
    editingId.value = item.id;
    form.category_slug = item.category_slug;
    form.doc_type = item.doc_type;
    form.title = item.title;
    form.year = item.year;
    form.document_number = item.document_number;
    form.description = item.description;
    form.file_size_label = item.file_size_label;
    form.external_url = item.file_path && item.file_path.startsWith('http') ? item.file_path : '';
    form.is_published = item.is_published;
    form.pdf_file = null;
    pdfFileName.value = item.file_path ? 'File PDF sudah terunggah (pilih file baru untuk mengganti)' : null;
    if (pdfInputRef.value) pdfInputRef.value.value = '';
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const onSelectPdf = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.type !== 'application/pdf' && !file.name.toLowerCase().endsWith('.pdf')) {
        notify.error('Format Tidak Valid', 'Dokumen wajib berformat PDF (.pdf).');
        return;
    }
    form.pdf_file = file;
    pdfFileName.value = `${file.name} (${(file.size / 1024 / 1024).toFixed(2)} MB)`;
};

const submit = () => {
    if (form.processing) return;
    const url = editingId.value ? `/admin/dokumen/${editingId.value}` : '/admin/dokumen';
    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Dokumen Diperbarui' : 'Dokumen Ditambahkan',
                'Repositori Dokumen Daerah telah diperbarui.'
            );
            showForm.value = false;
            editingId.value = null;
            form.reset();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    });
};

const toggleDoc = (item: RegionalDocumentItem) => {
    router.patch(
        `/admin/dokumen/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.success('Status Diperbarui', `Status publikasi "${item.title}" diubah.`),
        }
    );
};

const deleteDoc = async (item: RegionalDocumentItem) => {
    const ok = await confirmAction({
        title: `Hapus Dokumen?`,
        text: `"${item.title}" akan dihapus dari repositori publik.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/dokumen/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Dokumen Dihapus', `"${item.title}" berhasil dihapus.`),
    });
};
</script>

<template>
    <Head title="Dokumen Daerah - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Dokumen Daerah" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Repositori Dokumen Perencanaan, Kajian &amp; Analisis
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Manajemen Dokumen Daerah ({{ documents.length }})
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/dokumen/perencanaan"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <FileText class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Halaman Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                    <button
                        type="button"
                        class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        @click="openCreate"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Dokumen</span>
                    </button>
                </div>
            </div>

            <!-- Form Tambah / Ubah -->
            <section v-if="showForm" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                    <h3 class="text-sm font-extrabold text-[#024425]">
                        {{ editingId ? 'Ubah Dokumen Daerah' : 'Tambah Dokumen Daerah Baru' }}
                    </h3>
                    <button type="button" class="text-slate-500 hover:text-slate-800 cursor-pointer" @click="showForm = false">
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Kategori Repositori *</label>
                        <select v-model="form.category_slug" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="perencanaan">Dokumen Perencanaan</option>
                            <option value="kajian">Dokumen Kajian</option>
                            <option value="analisis">Dokumen Analisis</option>
                            <option value="laporan-iid">Laporan IID</option>
                            <option value="laporan-idsd">Laporan IDSD</option>
                            <option value="laporan-ipkd">Laporan IPKD</option>
                            <option value="laporan-lakip">Laporan LAKIP</option>
                        </select>
                    </div>
                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Singkat *</label>
                            <input v-model="form.doc_type" type="text" required placeholder="RKPD / RPJMD / Renstra" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun *</label>
                            <input v-model.number="form.year" type="number" min="2000" max="2050" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Lengkap Dokumen *</label>
                        <input v-model="form.title" type="text" required placeholder="Rencana Kerja Pemerintah Daerah (RKPD) Kabupaten Pringsewu..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>

                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nomor Regulasi / Dokumen *</label>
                        <input v-model="form.document_number" type="text" required placeholder="Perbup No. 18 Tahun 2025" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Label Ukuran (Otomatis saat upload PDF)</label>
                        <input v-model="form.file_size_label" type="text" placeholder="14.2 MB" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan / Deskripsi Dokumen</label>
                        <textarea v-model="form.description" rows="2" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Link Google Drive / URL Dokumen Eksternal (Opsional jika tidak unggah PDF lokal)</label>
                        <input v-model="form.external_url" type="url" placeholder="https://drive.google.com/file/d/.../view?usp=drive_link" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>

                    <!-- Upload PDF -->
                    <div class="md:col-span-2 flex flex-col sm:flex-row sm:items-center gap-3 p-4 rounded-sm bg-slate-50 border border-slate-200">
                        <div class="w-11 h-11 rounded-xs bg-rose-50 text-rose-700 flex items-center justify-center shrink-0">
                            <FileText class="w-5 h-5" />
                        </div>
                        <div class="space-y-1 flex-1 min-w-0">
                            <span class="block text-xs font-bold text-slate-800">Unggah Berkas Dokumen (PDF — Maks 25 MB)</span>
                            <p v-if="pdfFileName" class="text-[11px] font-semibold text-[#024425] truncate">{{ pdfFileName }}</p>
                            <label for="admin_doc_pdf" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors">
                                <Upload class="w-3.5 h-3.5" />
                                <span>Pilih File PDF</span>
                            </label>
                            <input id="admin_doc_pdf" ref="pdfInputRef" type="file" accept="application/pdf,.pdf" class="hidden" @change="onSelectPdf" />
                        </div>
                    </div>

                    <div class="md:col-span-2 flex items-center justify-between pt-2 border-t border-slate-100">
                        <label class="inline-flex items-center gap-2 text-xs font-bold text-slate-700 cursor-pointer">
                            <input v-model="form.is_published" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Publikasikan ke Portal Publik</span>
                        </label>
                        <div class="flex items-center gap-2">
                            <button type="button" class="px-4 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-700 cursor-pointer" @click="showForm = false">
                                Batal
                            </button>
                            <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingId ? 'Simpan Perubahan' : 'Simpan Dokumen' }}</span>
                            </button>
                        </div>
                    </div>
                </form>
            </section>

            <!-- Daftar Dokumen -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Dokumen ({{ filteredDocs.length }})
                    </h3>
                    <div class="flex flex-wrap items-center gap-2">
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                            <input v-model="searchQuery" type="text" placeholder="Cari dokumen..." class="pl-8 pr-3 py-1.5 rounded-xs border border-slate-200 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <select v-model="categoryFilter" class="px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white text-xs font-semibold">
                            <option value="all">Semua Kategori</option>
                            <option value="perencanaan">Dokumen Perencanaan</option>
                            <option value="kajian">Dokumen Kajian</option>
                            <option value="analisis">Dokumen Analisis</option>
                            <option value="laporan-iid">Laporan IID</option>
                            <option value="laporan-idsd">Laporan IDSD</option>
                            <option value="laporan-ipkd">Laporan IPKD</option>
                            <option value="laporan-lakip">Laporan LAKIP</option>
                        </select>
                    </div>
                </div>

                <ul class="divide-y divide-slate-100">
                    <li v-for="item in filteredDocs" :key="item.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                        <div class="space-y-1 min-w-0">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">{{ item.doc_type }}</span>
                                <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                    {{ categoryLabels[item.category_slug] || item.category_slug }}
                                </span>
                                <span class="text-[11px] font-mono text-slate-500">Tahun {{ item.year }} • {{ item.document_number }}</span>
                                <span v-if="!item.is_published" class="px-1.5 py-0.5 rounded-xs bg-rose-50 text-rose-700 text-[9px] font-bold">Disembunyikan</span>
                            </div>
                            <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ item.title }}</h4>
                            <p class="text-[11px] text-slate-500">
                                {{ item.file_size_label }} • {{ item.downloads_count }}x diunduh
                                <span v-if="item.file_path" class="text-[#006c3a] font-bold"> • PDF Terunggah</span>
                            </p>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-slate-100 text-slate-600 cursor-pointer" @click="toggleDoc(item)">
                                <EyeOff v-if="item.is_published" class="w-3.5 h-3.5" />
                                <Eye v-else class="w-3.5 h-3.5" />
                            </button>
                            <button type="button" class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-emerald-200 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white text-[11px] font-bold cursor-pointer transition-colors" @click="openEdit(item)">
                                <Pencil class="w-3 h-3" />
                                <span>Ubah</span>
                            </button>
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteDoc(item)">
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>

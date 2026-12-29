<script setup lang="ts">
import { ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Award as AwardIcon,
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
    Image as ImageIcon,
} from 'lucide-vue-next';

interface AwardItem {
    id: string;
    name: string;
    year: number;
    award_date: string;
    category: string;
    organizer: string;
    location: string | null;
    description: string;
    image_path: string | null;
    sort_order: number;
    is_published: boolean;
}

interface Props {
    awards: AwardItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Penghargaan Daerah' },
];

const editingId = ref<string | null>(null);
const showForm = ref(false);
const imagePreview = ref<string | null>(null);
const imageInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    name: '',
    year: 2026,
    award_date: '2026-03-11',
    category: 'Perencanaan Pembangunan',
    organizer: '',
    location: '',
    description: '',
    sort_order: props.awards.length + 1,
    is_published: true,
    image_file: null as File | null,
});

const openCreate = () => {
    editingId.value = null;
    form.reset();
    form.year = 2026;
    form.award_date = new Date().toISOString().slice(0, 10);
    form.category = 'Perencanaan Pembangunan';
    form.sort_order = props.awards.length + 1;
    form.is_published = true;
    imagePreview.value = null;
    if (imageInputRef.value) imageInputRef.value.value = '';
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const openEdit = (item: AwardItem) => {
    editingId.value = item.id;
    form.name = item.name;
    form.year = item.year;
    form.award_date = item.award_date;
    form.category = item.category;
    form.organizer = item.organizer;
    form.location = item.location ?? '';
    form.description = item.description;
    form.sort_order = item.sort_order;
    form.is_published = item.is_published;
    form.image_file = null;
    imagePreview.value = item.image_path;
    if (imageInputRef.value) imageInputRef.value.value = '';
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const onSelectImage = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.image_file = file;
    imagePreview.value = URL.createObjectURL(file);
};

const submit = () => {
    if (form.processing) return;
    const url = editingId.value ? `/admin/penghargaan/${editingId.value}` : '/admin/penghargaan';
    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Penghargaan Diperbarui' : 'Penghargaan Ditambahkan',
                'Daftar penghargaan publik telah diperbarui.'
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

const toggleItem = (item: AwardItem) => {
    router.patch(
        `/admin/penghargaan/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.success('Status Diperbarui', `Status publikasi "${item.name}" diubah.`),
        }
    );
};

const deleteItem = async (item: AwardItem) => {
    const ok = await confirmAction({
        title: 'Hapus Penghargaan?',
        text: `"${item.name}" akan dihapus dari halaman Penghargaan publik.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/penghargaan/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Penghargaan Dihapus', `"${item.name}" berhasil dihapus.`),
    });
};
</script>

<template>
    <Head title="Penghargaan Daerah - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Penghargaan Daerah" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Manajemen Prestasi &amp; Apresiasi Daerah
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Daftar Penghargaan BAPPERIDA ({{ awards.length }})
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/penghargaan"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <AwardIcon class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Halaman Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                    <button
                        type="button"
                        class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        @click="openCreate"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Penghargaan</span>
                    </button>
                </div>
            </div>

            <!-- Form -->
            <section v-if="showForm" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                    <h3 class="text-sm font-extrabold text-[#024425]">
                        {{ editingId ? 'Ubah Penghargaan' : 'Tambah Penghargaan Baru' }}
                    </h3>
                    <button type="button" class="text-slate-500 hover:text-slate-800 cursor-pointer" @click="showForm = false">
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Penghargaan *</label>
                        <input v-model="form.name" type="text" required placeholder="Contoh: Penghargaan Pembangunan Daerah (PPD) Terbaik I..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun *</label>
                            <input v-model.number="form.year" type="number" min="2000" max="2050" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tanggal *</label>
                            <input v-model="form.award_date" type="date" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Kategori *</label>
                        <input v-model="form.category" type="text" required placeholder="Inovasi Daerah / Perencanaan Pembangunan" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Instansi Pemberi *</label>
                        <input v-model="form.organizer" type="text" required placeholder="Kemendagri RI / Bappenas / Pemprov Lampung" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tempat / Lokasi</label>
                        <input v-model="form.location" type="text" placeholder="Jakarta / Bandar Lampung / Pringsewu" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi &amp; Capaian</label>
                        <textarea v-model="form.description" rows="2" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <!-- Upload Foto Penghargaan -->
                    <div class="md:col-span-2 flex flex-col sm:flex-row sm:items-center gap-4 p-4 rounded-sm bg-slate-50 border border-slate-200">
                        <div class="w-28 aspect-[16/10] rounded-xs border border-slate-300 bg-white overflow-hidden flex items-center justify-center shrink-0">
                            <img v-if="imagePreview" :src="imagePreview" alt="Preview" class="w-full h-full object-cover" />
                            <ImageIcon v-else class="w-6 h-6 text-slate-400" />
                        </div>
                        <div class="space-y-1">
                            <span class="block text-xs font-bold text-slate-800">Foto / Dokumentasi Penghargaan (JPG/PNG/WebP — Maks 4 MB)</span>
                            <label for="award_image_input" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors">
                                <Upload class="w-3.5 h-3.5" />
                                <span>{{ imagePreview ? 'Ganti Foto' : 'Unggah Foto' }}</span>
                            </label>
                            <input id="award_image_input" ref="imageInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectImage" />
                        </div>
                    </div>

                    <div class="md:col-span-2 flex items-center justify-between pt-2 border-t border-slate-100">
                        <label class="inline-flex items-center gap-2 text-xs font-bold text-slate-700 cursor-pointer">
                            <input v-model="form.is_published" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Publikasikan ke Halaman Penghargaan</span>
                        </label>
                        <div class="flex items-center gap-2">
                            <button type="button" class="px-4 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-700 cursor-pointer" @click="showForm = false">
                                Batal
                            </button>
                            <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingId ? 'Simpan Perubahan' : 'Simpan Penghargaan' }}</span>
                            </button>
                        </div>
                    </div>
                </form>
            </section>

            <!-- Daftar Penghargaan -->
            <section class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                <div
                    v-for="item in awards"
                    :key="item.id"
                    class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col justify-between"
                >
                    <div>
                        <div class="aspect-[16/9] bg-slate-100 overflow-hidden relative">
                            <img v-if="item.image_path" :src="item.image_path" :alt="item.name" class="w-full h-full object-cover" />
                            <span class="absolute top-2 left-2 px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">
                                {{ item.year }}
                            </span>
                            <span v-if="!item.is_published" class="absolute top-2 right-2 px-2 py-0.5 rounded-xs bg-rose-600 text-white text-[10px] font-bold">
                                Disembunyikan
                            </span>
                        </div>
                        <div class="p-4 space-y-1">
                            <span class="text-[10px] font-extrabold uppercase text-[#006c3a]">{{ item.category }}</span>
                            <h4 class="text-xs font-extrabold text-slate-900 line-clamp-2">{{ item.name }}</h4>
                            <p class="text-[11px] text-slate-500 line-clamp-1">{{ item.organizer }}</p>
                        </div>
                    </div>

                    <div class="px-4 py-2.5 bg-slate-50 border-t border-slate-100 flex items-center justify-end gap-1.5">
                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-slate-100 text-slate-600 cursor-pointer" @click="toggleItem(item)">
                            <EyeOff v-if="item.is_published" class="w-3.5 h-3.5" />
                            <Eye v-else class="w-3.5 h-3.5" />
                        </button>
                        <button type="button" class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-emerald-200 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white text-[11px] font-bold cursor-pointer" @click="openEdit(item)">
                            <Pencil class="w-3 h-3" />
                            <span>Ubah</span>
                        </button>
                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteItem(item)">
                            <Trash2 class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Image as ImageIcon,
    Upload,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    MapPin,
} from 'lucide-vue-next';

interface HeroSlideItem {
    id: string;
    tag: string;
    title: string;
    highlight: string;
    description: string;
    landmark: string;
    landmark_subtitle: string | null;
    landmark_badge: string;
    image_path: string;
    primary_cta_label: string | null;
    primary_cta_href: string | null;
    secondary_cta_label: string | null;
    secondary_cta_href: string | null;
    quick_stat_label: string | null;
    quick_stat_value: string | null;
    quick_stat_desc: string | null;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    slides: HeroSlideItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Hero Slider' },
];

const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const previewUrl = ref<string | null>(null);
const fileInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    tag: 'Pemerintah Kabupaten Pringsewu • BAPPERIDA',
    title: '',
    highlight: '',
    description: '',
    landmark: '',
    landmark_subtitle: '',
    landmark_badge: 'Ikon Daerah',
    primary_cta_label: 'Unduh Dokumen RKPD',
    primary_cta_href: '/dokumen',
    secondary_cta_label: 'Layanan & Aspirasi',
    secondary_cta_href: '/layanan',
    quick_stat_label: '',
    quick_stat_value: '',
    quick_stat_desc: '',
    sort_order: (props.slides?.length ?? 0) + 1,
    is_active: true,
    image: null as File | null,
});

const activeCount = computed(() => props.slides.filter((s) => s.is_active).length);

const handleFileSelect = (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    const allowed = ['image/jpeg', 'image/png', 'image/webp'];
    if (!allowed.includes(file.type)) {
        notify.error('Format File Ditolak', 'Hanya gambar JPG, PNG, atau WebP yang diperbolehkan.');
        input.value = '';
        return;
    }

    if (file.size > 4 * 1024 * 1024) {
        notify.error('Ukuran File Terlalu Besar', 'Ukuran gambar maksimal 4 MB.');
        input.value = '';
        return;
    }

    form.image = file;
    form.clearErrors('image');
    previewUrl.value = URL.createObjectURL(file);
};

const startEdit = (slide: HeroSlideItem) => {
    editingId.value = slide.id;
    form.tag = slide.tag;
    form.title = slide.title;
    form.highlight = slide.highlight;
    form.description = slide.description;
    form.landmark = slide.landmark;
    form.landmark_subtitle = slide.landmark_subtitle ?? '';
    form.landmark_badge = slide.landmark_badge;
    form.primary_cta_label = slide.primary_cta_label ?? '';
    form.primary_cta_href = slide.primary_cta_href ?? '';
    form.secondary_cta_label = slide.secondary_cta_label ?? '';
    form.secondary_cta_href = slide.secondary_cta_href ?? '';
    form.quick_stat_label = slide.quick_stat_label ?? '';
    form.quick_stat_value = slide.quick_stat_value ?? '';
    form.quick_stat_desc = slide.quick_stat_desc ?? '';
    form.sort_order = slide.sort_order;
    form.is_active = slide.is_active;
    form.image = null;
    previewUrl.value = slide.image_path;
    form.clearErrors();
    if (fileInputRef.value) fileInputRef.value.value = '';
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.tag = 'Pemerintah Kabupaten Pringsewu • BAPPERIDA';
    form.landmark_badge = 'Ikon Daerah';
    form.primary_cta_label = 'Unduh Dokumen RKPD';
    form.primary_cta_href = '/dokumen';
    form.secondary_cta_label = 'Layanan & Aspirasi';
    form.secondary_cta_href = '/layanan';
    form.sort_order = (props.slides?.length ?? 0) + 1;
    form.is_active = true;
    form.image = null;
    previewUrl.value = null;
    form.clearErrors();
    if (fileInputRef.value) fileInputRef.value.value = '';
};

const submit = () => {
    if (form.processing) return;

    if (!editingId.value && !form.image) {
        notify.warning('Gambar Belum Dipilih', 'Silakan unggah gambar hero slider (JPG, PNG, atau WebP, maks 4 MB).');
        return;
    }

    const url = editingId.value
        ? `/admin/beranda/hero-slider/${editingId.value}`
        : '/admin/beranda/hero-slider';

    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Slide Diperbarui' : 'Slide Ditambahkan',
                'Hero slider beranda telah diperbarui di halaman publik.'
            );
            cancelEdit();
        },
        onError: (errors) => {
            const msg = Object.values(errors)[0] || 'Periksa kembali input Anda.';
            notify.error('Gagal Menyimpan', msg);
        },
    });
};

const handleToggle = (slide: HeroSlideItem) => {
    if (togglingId.value) return;
    togglingId.value = slide.id;

    router.patch(
        `/admin/beranda/hero-slider/${slide.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.info(
                    slide.is_active ? 'Slide Dinonaktifkan' : 'Slide Diaktifkan',
                    `Slide "${slide.title}" berhasil ${slide.is_active ? 'disembunyikan' : 'ditampilkan'}.`
                );
            },
            onError: () => {
                notify.error('Gagal Mengubah Status', 'Terjadi kendala saat memperbarui status slide.');
            },
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (slide: HeroSlideItem) => {
    const confirmed = await confirmAction({
        title: 'Hapus Slide Hero?',
        text: `Slide "${slide.title} ${slide.highlight}" (${slide.landmark}) akan dihapus dari beranda.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });

    if (!confirmed) return;

    router.delete(`/admin/beranda/hero-slider/${slide.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Slide Dihapus', 'Slide hero telah dihapus dari daftar aktif.');
            if (editingId.value === slide.id) {
                cancelEdit();
            }
        },
        onError: () => {
            notify.error('Gagal Menghapus', 'Terjadi kendala saat menghapus slide.');
        },
    });
};
</script>

<template>
    <Head title="Hero Slider - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Hero Slider" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Hero Slider Beranda
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Unggah gambar latar berkualitas tinggi, atur judul, lokasi ikonik Pringsewu, dan tombol aksi beranda.
                    </p>
                </div>
                <div class="text-xs font-semibold text-slate-500">
                    Aktif: <span class="font-extrabold text-[#024425]">{{ activeCount }}</span> dari {{ slides.length }} slide
                </div>
            </div>

            <!-- ADD / EDIT FORM -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Slide Hero' : 'Tambah Slide Hero Baru' }}</span>
                    </h3>
                    <button
                        v-if="editingId"
                        type="button"
                        class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                        @click="cancelEdit"
                    >
                        <X class="w-3.5 h-3.5" />
                        <span>Batal Ubah</span>
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                    <!-- Left: Image Upload & Preview -->
                    <div class="lg:col-span-5 space-y-4">
                        <div class="space-y-1.5">
                            <label class="block text-xs font-bold text-slate-700">
                                Gambar Latar Hero <span v-if="!editingId" class="text-rose-600">*</span>
                            </label>

                            <div class="relative rounded-md border border-dashed border-slate-300 bg-slate-50 overflow-hidden aspect-[16/10] flex items-center justify-center group">
                                <img
                                    v-if="previewUrl"
                                    :src="previewUrl"
                                    alt="Pratinjau Hero"
                                    class="w-full h-full object-cover"
                                />
                                <div v-else class="text-center p-6 space-y-2">
                                    <ImageIcon class="w-8 h-8 text-slate-400 mx-auto" />
                                    <p class="text-xs font-semibold text-slate-600">
                                        Belum ada gambar dipilih
                                    </p>
                                    <p class="text-[11px] text-slate-400">
                                        Rekomendasi rasio 16:9 (JPG, PNG, WebP • Maks 4 MB)
                                    </p>
                                </div>

                                <label
                                    for="hero_image_input"
                                    class="absolute inset-0 bg-[#024425]/0 group-hover:bg-[#024425]/55 flex items-center justify-center transition-colors cursor-pointer"
                                >
                                    <span class="opacity-0 group-hover:opacity-100 inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md bg-white text-[#024425] text-xs font-bold shadow-sm transition-opacity">
                                        <Upload class="w-3.5 h-3.5" />
                                        <span>{{ previewUrl ? 'Ganti Gambar' : 'Pilih Gambar' }}</span>
                                    </span>
                                </label>

                                <input
                                    id="hero_image_input"
                                    ref="fileInputRef"
                                    type="file"
                                    accept="image/jpeg,image/png,image/webp"
                                    class="hidden"
                                    @change="handleFileSelect"
                                />
                            </div>

                            <div class="flex items-center justify-between text-[11px] text-slate-500">
                                <span>Format: JPG, PNG, WebP (Maks. 4 MB)</span>
                                <label for="hero_image_input" class="font-bold text-[#006c3a] hover:text-[#024425] cursor-pointer">
                                    Unggah File
                                </label>
                            </div>

                            <p v-if="form.errors.image" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.image }}
                            </p>
                        </div>

                        <!-- Landmark Metadata -->
                        <div class="p-4 rounded-md border border-slate-200 bg-slate-50/60 space-y-3">
                            <span class="block text-xs font-bold text-[#024425]">
                                Informasi Lokasi / Landmark
                            </span>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                <div>
                                    <label for="landmark" class="block text-[11px] font-bold text-slate-700 mb-1">
                                        Nama Lokasi <span class="text-rose-600">*</span>
                                    </label>
                                    <input
                                        id="landmark"
                                        v-model="form.landmark"
                                        type="text"
                                        required
                                        placeholder="Tugu Selamat Datang Pringsewu"
                                        class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                    />
                                </div>
                                <div>
                                    <label for="landmark_badge" class="block text-[11px] font-bold text-slate-700 mb-1">
                                        Label Lokasi <span class="text-rose-600">*</span>
                                    </label>
                                    <input
                                        id="landmark_badge"
                                        v-model="form.landmark_badge"
                                        type="text"
                                        required
                                        placeholder="Ikon Selamat Datang"
                                        class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                    />
                                </div>
                            </div>

                            <div>
                                <label for="landmark_subtitle" class="block text-[11px] font-bold text-slate-700 mb-1">
                                    Keterangan Lokasi (Opsional)
                                </label>
                                <input
                                    id="landmark_subtitle"
                                    v-model="form.landmark_subtitle"
                                    type="text"
                                    placeholder="Gerbang Ikonik Bambu Bermahkota Siger Emas Lampung"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                            </div>
                        </div>
                    </div>

                    <!-- Right: Text Content, CTAs & Order -->
                    <div class="lg:col-span-7 space-y-4">
                        <div>
                            <label for="tag" class="block text-xs font-bold text-slate-700 mb-1">
                                Tagline Atas <span class="text-rose-600">*</span>
                            </label>
                            <input
                                id="tag"
                                v-model="form.tag"
                                type="text"
                                required
                                placeholder="Pemerintah Kabupaten Pringsewu • BAPPERIDA"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div>
                                <label for="title" class="block text-xs font-bold text-slate-700 mb-1">
                                    Judul Baris Pertama <span class="text-rose-600">*</span>
                                </label>
                                <input
                                    id="title"
                                    v-model="form.title"
                                    type="text"
                                    required
                                    placeholder="Merencanakan Pembangunan,"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                            </div>
                            <div>
                                <label for="highlight" class="block text-xs font-bold text-slate-700 mb-1">
                                    Judul Sorotan (Baris Kedua) <span class="text-rose-600">*</span>
                                </label>
                                <input
                                    id="highlight"
                                    v-model="form.highlight"
                                    type="text"
                                    required
                                    placeholder="Menggerakkan Riset & Inovasi"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                            </div>
                        </div>

                        <div>
                            <label for="description" class="block text-xs font-bold text-slate-700 mb-1">
                                Deskripsi Singkat <span class="text-rose-600">*</span>
                            </label>
                            <textarea
                                id="description"
                                v-model="form.description"
                                rows="3"
                                required
                                placeholder="Deskripsi singkat yang tampil di bawah judul hero..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 leading-relaxed focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                        </div>

                        <!-- CTA Buttons -->
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div class="p-3 rounded-md border border-slate-200 space-y-2">
                                <span class="block text-[11px] font-bold text-[#024425]">Tombol Utama</span>
                                <input
                                    v-model="form.primary_cta_label"
                                    type="text"
                                    placeholder="Label tombol (cth: Unduh RKPD)"
                                    class="w-full px-2.5 py-1.5 rounded-sm border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                                />
                                <input
                                    v-model="form.primary_cta_href"
                                    type="text"
                                    placeholder="URL (/dokumen atau https://...)"
                                    class="w-full px-2.5 py-1.5 rounded-sm border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]"
                                />
                            </div>
                            <div class="p-3 rounded-md border border-slate-200 space-y-2">
                                <span class="block text-[11px] font-bold text-[#024425]">Tombol Sekunder</span>
                                <input
                                    v-model="form.secondary_cta_label"
                                    type="text"
                                    placeholder="Label tombol (cth: Layanan)"
                                    class="w-full px-2.5 py-1.5 rounded-sm border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                                />
                                <input
                                    v-model="form.secondary_cta_href"
                                    type="text"
                                    placeholder="URL (/layanan atau https://...)"
                                    class="w-full px-2.5 py-1.5 rounded-sm border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]"
                                />
                            </div>
                        </div>

                        <!-- Order & Active + Submit -->
                        <div class="flex flex-wrap items-end justify-between gap-4 pt-2 border-t border-slate-100">
                            <div class="flex items-center gap-3">
                                <div class="w-24">
                                    <label for="sort_order" class="block text-[11px] font-bold text-slate-700 mb-1">
                                        Urutan
                                    </label>
                                    <input
                                        id="sort_order"
                                        v-model.number="form.sort_order"
                                        type="number"
                                        min="0"
                                        max="9999"
                                        class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-900 outline-none focus:border-[#006c3a]"
                                    />
                                </div>

                                <label class="flex items-center gap-2 px-3 py-2 rounded-md border border-slate-300 bg-slate-50 cursor-pointer mt-5">
                                    <input
                                        v-model="form.is_active"
                                        type="checkbox"
                                        class="w-4 h-4 accent-[#024425] cursor-pointer"
                                    />
                                    <span class="text-xs font-semibold text-slate-700">
                                        {{ form.is_active ? 'Aktif di Beranda' : 'Draft' }}
                                    </span>
                                </label>
                            </div>

                            <button
                                type="submit"
                                :disabled="form.processing"
                                class="nav-gloss inline-flex items-center justify-center gap-2 px-6 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] disabled:opacity-65 disabled:cursor-not-allowed transition-all shadow-xs cursor-pointer"
                            >
                                <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                                <Save v-else class="w-4 h-4" />
                                <span>
                                    {{
                                        form.processing
                                            ? 'Mengunggah & Menyimpan...'
                                            : editingId
                                              ? 'Simpan Perubahan Slide'
                                              : 'Simpan Slide Baru'
                                    }}
                                </span>
                            </button>
                        </div>
                    </div>
                </form>
            </section>

            <!-- EXISTING SLIDES GALLERY -->
            <section class="space-y-3">
                <h3 class="text-sm font-bold text-[#024425]">
                    Daftar Slide Hero Terdaftar ({{ slides.length }})
                </h3>

                <div v-if="slides.length === 0" class="bg-white rounded-md border border-slate-200 p-10 text-center text-xs text-slate-500">
                    Belum ada slide hero tersimpan.
                </div>

                <div v-else class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-5">
                    <article
                        v-for="slide in slides"
                        :key="slide.id"
                        :class="[
                            editingId === slide.id ? 'ring-2 ring-[#006c3a] border-[#006c3a]' : 'border-slate-200/90',
                            'bg-white rounded-md border shadow-2xs overflow-hidden flex flex-col',
                        ]"
                    >
                        <!-- Thumbnail -->
                        <div class="relative aspect-[16/9] bg-slate-900 overflow-hidden">
                            <img
                                :src="slide.image_path"
                                :alt="slide.landmark"
                                class="w-full h-full object-cover"
                            />
                            <div class="absolute inset-0 bg-gradient-to-t from-slate-950/75 via-transparent to-slate-950/30" />

                            <div class="absolute top-2.5 left-2.5 flex items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold tabular-nums">
                                    #{{ slide.sort_order }}
                                </span>
                                <span
                                    :class="[
                                        slide.is_active
                                            ? 'bg-emerald-500 text-white'
                                            : 'bg-slate-700 text-slate-200',
                                        'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold',
                                    ]"
                                >
                                    <CheckCircle2 v-if="slide.is_active" class="w-3 h-3" />
                                    <PauseCircle v-else class="w-3 h-3" />
                                    <span>{{ slide.is_active ? 'Aktif' : 'Nonaktif' }}</span>
                                </span>
                            </div>

                            <div class="absolute bottom-2.5 left-2.5 right-2.5 flex items-center gap-1.5 text-white">
                                <MapPin class="w-3.5 h-3.5 text-emerald-300 shrink-0" />
                                <span class="text-[11px] font-bold truncate">{{ slide.landmark }}</span>
                            </div>
                        </div>

                        <!-- Card Content -->
                        <div class="p-4 flex-1 flex flex-col justify-between gap-4">
                            <div class="space-y-1">
                                <span class="text-[10px] font-bold uppercase tracking-wider text-[#006c3a] block truncate">
                                    {{ slide.tag }}
                                </span>
                                <h4 class="text-sm font-extrabold text-slate-900 leading-snug">
                                    {{ slide.title }} <span class="text-[#006c3a]">{{ slide.highlight }}</span>
                                </h4>
                                <p class="text-xs text-slate-500 line-clamp-2 leading-relaxed">
                                    {{ slide.description }}
                                </p>
                            </div>

                            <div class="flex items-center justify-between gap-2 pt-3 border-t border-slate-100">
                                <button
                                    type="button"
                                    :disabled="togglingId === slide.id"
                                    class="px-2.5 py-1.5 rounded-sm text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 text-slate-700 transition-colors cursor-pointer disabled:opacity-50"
                                    @click="handleToggle(slide)"
                                >
                                    <Loader2 v-if="togglingId === slide.id" class="w-3.5 h-3.5 animate-spin" />
                                    <span v-else>{{ slide.is_active ? 'Nonaktifkan' : 'Aktifkan' }}</span>
                                </button>

                                <div class="flex items-center gap-1.5">
                                    <button
                                        type="button"
                                        title="Ubah Slide"
                                        class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 hover:border-[#006c3a]/40 text-[11px] font-semibold text-slate-700 hover:text-[#024425] transition-colors cursor-pointer"
                                        @click="startEdit(slide)"
                                    >
                                        <Pencil class="w-3.5 h-3.5" />
                                        <span>Ubah</span>
                                    </button>
                                    <button
                                        type="button"
                                        title="Hapus Slide"
                                        class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-rose-50 hover:border-rose-300 text-slate-600 hover:text-rose-700 transition-colors cursor-pointer"
                                        @click="handleDelete(slide)"
                                    >
                                        <Trash2 class="w-3.5 h-3.5" />
                                    </button>
                                </div>
                            </div>
                        </div>
                    </article>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

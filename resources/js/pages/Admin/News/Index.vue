<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import RichTextEditor from '@/components/RichTextEditor.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    Upload,
    X,
    CheckCircle2,
    PauseCircle,
    Star,
    Search,
    Image as ImageIcon,
    Eye,
    MessageSquareOff,
    ExternalLink,
    Presentation,
    Wand2,
} from 'lucide-vue-next';

interface NewsCategoryItem {
    id: string;
    code: string;
    name: string;
    slug: string;
}

interface NewsArticleItem {
    id: string;
    category_id: string;
    category_code: string;
    category_name: string;
    category_slug: string;
    title: string;
    slug: string;
    excerpt: string;
    content: string;
    featured_image: string | null;
    meta_description: string | null;
    views_count: number;
    is_published: boolean;
    is_featured: boolean;
    show_in_hero_slider: boolean;
    show_in_running_text?: boolean;
    allow_comments: boolean;
    published_at: string | null;
}

interface Props {
    articles: NewsArticleItem[];
    categories: NewsCategoryItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Berita 6 Bidang' },
];

const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const filterBidang = ref('semua');
const searchQuery = ref('');
const previewImage = ref<string | null>(null);
const fileInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    category_id: props.categories[0]?.id ?? '',
    title: '',
    excerpt: '',
    content: '',
    meta_description: '',
    is_published: true,
    is_featured: false,
    show_in_hero_slider: false,
    show_in_running_text: false,
    allow_comments: true,
    featured_image_file: null as File | null,
});

const filteredArticles = computed(() => {
    return props.articles.filter((a) => {
        const matchBidang = filterBidang.value === 'semua' || a.category_slug === filterBidang.value;
        const q = searchQuery.value.trim().toLowerCase();
        const matchQuery =
            !q ||
            a.title.toLowerCase().includes(q) ||
            a.excerpt.toLowerCase().includes(q) ||
            a.category_code.toLowerCase().includes(q);
        return matchBidang && matchQuery;
    });
});

const publishedCount = computed(() => props.articles.filter((a) => a.is_published).length);

const plainContentText = computed(() => {
    const raw = form.content || '';
    if (!raw.trim()) return '';
    // Gunakan DOMParser / strip tag agar entitas HTML (&nbsp;, &amp;, dll.) terdekode rapi
    const div = typeof document !== 'undefined' ? document.createElement('div') : null;
    if (div) {
        div.innerHTML = raw
            .replace(/<\/(p|div|h2|h3|h4|li|blockquote|br)\s*>/gi, ' ')
            .replace(/<br\s*\/?>/gi, ' ');
        return (div.textContent || div.innerText || '').replace(/\s+/g, ' ').trim();
    }
    return raw.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
});

const canGenerateExcerpt = computed(() => plainContentText.value.length >= 20);

const generateAutoExcerpt = () => {
    if (!canGenerateExcerpt.value) {
        notify.info('Isi Berita Masih Kosong', 'Tuliskan isi lengkap berita terlebih dahulu sebelum membuat ringkasan otomatis.');
        return;
    }

    const clean = plainContentText.value;
    // Pisahkan menjadi kalimat utuh berdasarkan titik, tanda tanya, atau seru
    const sentences = clean.match(/[^.!?]+[.!?]+/g)?.map((s) => s.trim()).filter(Boolean) ?? [];

    let summary = '';
    if (sentences.length > 0) {
        for (const sentence of sentences) {
            const candidate = summary ? `${summary} ${sentence}` : sentence;
            if (candidate.length <= 260) {
                summary = candidate;
                if (summary.length >= 130) break;
            } else if (!summary) {
                summary = sentence.slice(0, 255).replace(/\s+\S*$/, '').trim() + '...';
                break;
            } else {
                break;
            }
        }
    } else {
        summary = clean.length > 260 ? clean.slice(0, 255).replace(/\s+\S*$/, '').trim() + '...' : clean;
    }

    form.excerpt = summary;
    form.clearErrors('excerpt');
    notify.success('Ringkasan Dibuat', 'Ringkasan otomatis berhasil dihasilkan dari isi lengkap berita.');
};

const formatDate = (iso: string | null): string => {
    if (!iso) return 'Draft';
    try {
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'short',
            year: 'numeric',
        }).format(new Date(iso));
    } catch {
        return iso;
    }
};

const handleImageSelect = (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.error('Format Ditolak', 'Hanya gambar JPG, PNG, atau WebP yang diperbolehkan.');
        input.value = '';
        return;
    }

    if (file.size > 4 * 1024 * 1024) {
        notify.error('Ukuran Terlalu Besar', 'Ukuran gambar sampul maksimal 4 MB.');
        input.value = '';
        return;
    }

    form.featured_image_file = file;
    previewImage.value = URL.createObjectURL(file);
    form.clearErrors('featured_image_file');
};

const startEdit = (article: NewsArticleItem) => {
    editingId.value = article.id;
    form.category_id = article.category_id;
    form.title = article.title;
    form.excerpt = article.excerpt;
    form.content = article.content;
    form.meta_description = article.meta_description ?? '';
    form.is_published = article.is_published;
    form.is_featured = article.is_featured;
    form.show_in_hero_slider = article.show_in_hero_slider;
    form.show_in_running_text = Boolean(article.show_in_running_text);
    form.allow_comments = article.allow_comments;
    form.featured_image_file = null;
    previewImage.value = article.featured_image;
    if (fileInputRef.value) fileInputRef.value.value = '';
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.category_id = props.categories[0]?.id ?? '';
    form.is_published = true;
    form.is_featured = false;
    form.show_in_hero_slider = false;
    form.show_in_running_text = false;
    form.allow_comments = true;
    form.featured_image_file = null;
    previewImage.value = null;
    if (fileInputRef.value) fileInputRef.value.value = '';
    form.clearErrors();
};

const submit = () => {
    if (form.processing) return;

    const url = editingId.value ? `/admin/berita/${editingId.value}` : '/admin/berita';

    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Berita Diperbarui' : 'Berita Diterbitkan',
                'Konten berita 6 bidang telah tersimpan di MariaDB.'
            );
            cancelEdit();
        },
        onError: (errors) => {
            const msg = Object.values(errors)[0] || 'Periksa kembali input Anda.';
            notify.error('Gagal Menyimpan', msg);
        },
    });
};

const handleToggle = (article: NewsArticleItem) => {
    if (togglingId.value) return;
    togglingId.value = article.id;

    router.patch(
        `/admin/berita/${article.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.info(
                    article.is_published ? 'Dipindahkan ke Draft' : 'Berita Dipublikasikan',
                    `"${article.title.slice(0, 60)}" berhasil diperbarui.`
                );
            },
            onError: () => {
                notify.error('Gagal Mengubah Status', 'Terjadi kendala saat memperbarui status.');
            },
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (article: NewsArticleItem) => {
    const ok = await confirmAction({
        title: 'Hapus Berita?',
        text: `Berita "${article.title}" akan dihapus dari portal publik.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });

    if (!ok) return;

    router.delete(`/admin/berita/${article.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Berita Dihapus', 'Berita telah dihapus dari daftar aktif.');
            if (editingId.value === article.id) cancelEdit();
        },
        onError: () => {
            notify.error('Gagal Menghapus', 'Terjadi kendala saat menghapus berita.');
        },
    });
};
</script>

<template>
    <Head title="Berita 6 Bidang - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Berita 6 Bidang" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Warta & Berita 6 Bidang
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Publikasikan berita resmi dari Bidang Umum, PPE, PPM, PSDA, IPW, dan RIDA lengkap dengan optimasi SEO.
                    </p>
                </div>
                <div class="text-xs font-semibold text-slate-500">
                    Terbit: <span class="font-extrabold text-[#024425]">{{ publishedCount }}</span> dari {{ articles.length }} berita
                </div>
            </div>

            <!-- FORM TAMBAH / EDIT BERITA -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Artikel Berita' : 'Tulis Berita Baru' }}</span>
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
                    <!-- Left: Cover Upload & Category -->
                    <div class="lg:col-span-4 space-y-4">
                        <div class="space-y-1.5">
                            <label class="block text-xs font-bold text-slate-700">
                                Foto Sampul Berita
                            </label>
                            <div class="relative rounded-md border border-dashed border-slate-300 bg-slate-50 overflow-hidden aspect-[16/10] flex items-center justify-center group">
                                <img
                                    v-if="previewImage"
                                    :src="previewImage"
                                    alt="Pratinjau Sampul"
                                    class="w-full h-full object-cover"
                                />
                                <div v-else class="text-center p-4 space-y-1.5">
                                    <ImageIcon class="w-7 h-7 text-slate-400 mx-auto" />
                                    <p class="text-[11px] font-semibold text-slate-600">Pilih Foto Sampul</p>
                                    <p class="text-[10px] text-slate-400">JPG, PNG, WebP • Maks 4 MB</p>
                                </div>

                                <label
                                    for="news_cover_upload"
                                    class="absolute inset-0 bg-[#024425]/0 group-hover:bg-[#024425]/55 flex items-center justify-center transition-colors cursor-pointer"
                                >
                                    <span class="opacity-0 group-hover:opacity-100 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-md bg-white text-[#024425] text-xs font-bold shadow-sm transition-opacity">
                                        <Upload class="w-3.5 h-3.5" />
                                        <span>{{ previewImage ? 'Ganti Foto' : 'Unggah Foto' }}</span>
                                    </span>
                                </label>
                                <input
                                    id="news_cover_upload"
                                    ref="fileInputRef"
                                    type="file"
                                    accept="image/jpeg,image/png,image/webp"
                                    class="hidden"
                                    @change="handleImageSelect"
                                />
                            </div>
                            <p v-if="form.errors.featured_image_file" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.featured_image_file }}
                            </p>
                        </div>

                        <div>
                            <label for="news_category" class="block text-xs font-bold text-slate-700 mb-1">
                                Bidang / Kategori <span class="text-rose-600">*</span>
                            </label>
                            <select
                                id="news_category"
                                v-model="form.category_id"
                                required
                                class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold text-slate-800 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            >
                                <option v-for="cat in categories" :key="cat.id" :value="cat.id">
                                    {{ cat.code }} — {{ cat.name }}
                                </option>
                            </select>
                        </div>

                        <div>
                            <label for="news_meta" class="block text-xs font-bold text-slate-700 mb-1">
                                Meta Description SEO (Opsional)
                            </label>
                            <textarea
                                id="news_meta"
                                v-model="form.meta_description"
                                rows="2"
                                maxlength="320"
                                placeholder="Ringkasan singkat untuk hasil pencarian Google (otomatis dari kutipan jika kosong)"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                            />
                        </div>

                        <div class="flex flex-col gap-2 pt-1">
                            <label class="flex items-center gap-2.5 p-2.5 rounded-md border border-slate-200 bg-slate-50 cursor-pointer">
                                <input v-model="form.is_published" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span class="text-xs font-semibold text-slate-700">Publikasikan langsung</span>
                            </label>
                            <label class="flex items-center gap-2.5 p-2.5 rounded-md border border-slate-200 bg-slate-50 cursor-pointer">
                                <input v-model="form.is_featured" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span class="text-xs font-semibold text-slate-700">Tandai sebagai Berita Utama (Headline)</span>
                            </label>
                            <label class="flex items-start gap-2.5 p-2.5 rounded-md border border-emerald-200/80 bg-emerald-50/50 cursor-pointer">
                                <input v-model="form.show_in_hero_slider" type="checkbox" class="w-4 h-4 accent-[#024425] mt-0.5" />
                                <span class="text-xs leading-snug">
                                    <strong class="block font-bold text-[#024425]">Munculkan di Hero Slider Beranda</strong>
                                    <span class="text-[11px] text-slate-500">Berita ini akan tayang otomatis pada urutan paling awal Hero Slider.</span>
                                </span>
                            </label>
                            <label class="flex items-start gap-2.5 p-2.5 rounded-md border border-sky-200/80 bg-sky-50/50 cursor-pointer">
                                <input v-model="form.show_in_running_text" type="checkbox" class="w-4 h-4 accent-[#024425] mt-0.5" />
                                <span class="text-xs leading-snug">
                                    <strong class="block font-bold text-[#024425]">Munculkan di Teks Berjalan (Info Terkini)</strong>
                                    <span class="text-[11px] text-slate-500">Judul berita ini otomatis menjadi teks berjalan Info Terkini dan mengarah langsung ke berita saat diklik.</span>
                                </span>
                            </label>
                            <label class="flex items-center gap-2.5 p-2.5 rounded-md border border-slate-200 bg-slate-50 cursor-pointer">
                                <input v-model="form.allow_comments" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span class="text-xs font-semibold text-slate-700">Izinkan komentar pembaca</span>
                            </label>
                        </div>
                    </div>

                    <!-- Right: Title, Excerpt, Content -->
                    <div class="lg:col-span-8 space-y-4">
                        <div>
                            <label for="news_title" class="block text-xs font-bold text-slate-700 mb-1">
                                Judul Berita <span class="text-rose-600">*</span>
                            </label>
                            <input
                                id="news_title"
                                v-model="form.title"
                                type="text"
                                required
                                maxlength="255"
                                placeholder="Masukkan judul berita yang informatif & ramah SEO..."
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-sm font-semibold text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                            <p v-if="form.errors.title" class="text-xs text-rose-600 mt-1 font-medium">
                                {{ form.errors.title }}
                            </p>
                        </div>

                        <div>
                            <div class="flex flex-wrap items-center justify-between gap-2 mb-1">
                                <label for="news_excerpt" class="block text-xs font-bold text-slate-700">
                                    Ringkasan / Cuplikan Berita <span class="text-rose-600">*</span>
                                </label>
                                <button
                                    type="button"
                                    :disabled="!canGenerateExcerpt"
                                    :title="
                                        canGenerateExcerpt
                                            ? 'Hasilkan ringkasan otomatis dari isi lengkap berita'
                                            : 'Tulis isi lengkap berita terlebih dahulu (minimal 20 karakter) untuk mengaktifkan fitur ini'
                                    "
                                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-sm text-[11px] font-bold border transition-colors bg-emerald-50 text-[#024425] border-emerald-200 hover:bg-[#024425] hover:text-white hover:border-[#024425] disabled:bg-slate-100 disabled:text-slate-400 disabled:border-slate-200 disabled:cursor-not-allowed cursor-pointer"
                                    @click="generateAutoExcerpt"
                                >
                                    <Wand2 class="w-3 h-3" />
                                    <span>Generate Ringkasan Otomatis</span>
                                </button>
                            </div>
                            <textarea
                                id="news_excerpt"
                                v-model="form.excerpt"
                                rows="2"
                                required
                                maxlength="600"
                                placeholder="Ringkasan 1-2 kalimat yang tampil pada kartu warta di beranda..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 leading-relaxed focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                            <p v-if="!canGenerateExcerpt" class="text-[11px] text-slate-400 mt-1">
                                Tombol <strong>Generate Ringkasan Otomatis</strong> akan aktif otomatis setelah Anda menulis Isi Lengkap Berita di bawah.
                            </p>
                            <p v-if="form.errors.excerpt" class="text-xs text-rose-600 mt-1 font-medium">
                                {{ form.errors.excerpt }}
                            </p>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">
                                Isi Lengkap Berita <span class="text-rose-600">*</span>
                            </label>
                            <RichTextEditor
                                v-model="form.content"
                                placeholder="Tuliskan isi lengkap berita kegiatan, kebijakan, atau riset bidang terkait..."
                            />
                            <p v-if="form.errors.content" class="text-xs text-rose-600 mt-1 font-medium">
                                {{ form.errors.content }}
                            </p>
                        </div>

                        <div class="pt-2 flex items-center justify-end border-t border-slate-100">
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
                                            ? 'Menyimpan Berita...'
                                            : editingId
                                              ? 'Simpan Perubahan'
                                              : 'Terbitkan Berita'
                                    }}
                                </span>
                            </button>
                        </div>
                    </div>
                </form>
            </section>

            <!-- FILTER & DAFTAR BERITA -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-4 border-b border-slate-100 flex flex-col md:flex-row md:items-center justify-between gap-3">
                    <div class="flex flex-wrap items-center gap-1.5">
                        <button
                            type="button"
                            :class="[
                                filterBidang === 'semua'
                                    ? 'bg-[#024425] text-white'
                                    : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                'px-3 py-1.5 rounded-sm text-[11px] font-bold transition-colors cursor-pointer',
                            ]"
                            @click="filterBidang = 'semua'"
                        >
                            Semua ({{ articles.length }})
                        </button>
                        <button
                            v-for="cat in categories"
                            :key="cat.id"
                            type="button"
                            :class="[
                                filterBidang === cat.slug
                                    ? 'bg-[#024425] text-white'
                                    : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                'px-3 py-1.5 rounded-sm text-[11px] font-bold transition-colors cursor-pointer',
                            ]"
                            @click="filterBidang = cat.slug"
                        >
                            {{ cat.code }}
                        </button>
                    </div>

                    <div class="relative w-full md:w-64">
                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari judul berita..."
                            class="w-full pl-9 pr-3 py-1.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                </div>

                <div v-if="filteredArticles.length === 0" class="p-10 text-center text-xs text-slate-500">
                    Tidak ada berita yang sesuai filter.
                </div>

                <ul v-else class="divide-y divide-slate-100">
                    <li
                        v-for="art in filteredArticles"
                        :key="art.id"
                        :class="[
                            editingId === art.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50/70',
                            'p-4 sm:px-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4 transition-colors',
                        ]"
                    >
                        <div class="flex items-start gap-3.5 min-w-0 flex-1">
                            <div class="w-20 h-14 rounded-sm bg-slate-100 border border-slate-200 overflow-hidden shrink-0">
                                <img
                                    :src="art.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                    :alt="art.title"
                                    class="w-full h-full object-cover"
                                />
                            </div>
                            <div class="min-w-0 space-y-1">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">
                                        {{ art.category_code }}
                                    </span>
                                    <span
                                        :class="[
                                            art.is_published
                                                ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                : 'bg-slate-100 text-slate-500 border-slate-200',
                                            'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                        ]"
                                    >
                                        <CheckCircle2 v-if="art.is_published" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ art.is_published ? 'Terbit' : 'Draft' }}</span>
                                    </span>
                                    <span
                                        v-if="art.is_featured"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-amber-50 text-amber-800 border border-amber-200 text-[10px] font-bold"
                                    >
                                        <Star class="w-2.5 h-2.5 fill-amber-500 text-amber-500" />
                                        <span>Headline</span>
                                    </span>
                                    <span
                                        v-if="art.show_in_hero_slider"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-teal-50 text-[#024425] border border-teal-200 text-[10px] font-bold"
                                    >
                                        <Presentation class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <span>Hero Slider</span>
                                    </span>
                                    <span
                                        v-if="!art.allow_comments"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-slate-100 text-slate-600 border border-slate-200 text-[10px] font-semibold"
                                    >
                                        <MessageSquareOff class="w-2.5 h-2.5" />
                                        <span>Komentar Nonaktif</span>
                                    </span>
                                    <span class="text-[11px] text-slate-400">
                                        {{ formatDate(art.published_at) }}
                                    </span>
                                    <span class="inline-flex items-center gap-1 text-[11px] text-slate-400">
                                        <Eye class="w-3 h-3" /> {{ art.views_count }}
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900 line-clamp-1">
                                    {{ art.title }}
                                </h4>
                                <p class="text-xs text-slate-500 line-clamp-1">
                                    {{ art.excerpt }}
                                </p>
                            </div>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <a
                                v-if="art.is_published"
                                :href="`/berita/${art.slug}`"
                                target="_blank"
                                rel="noopener noreferrer"
                                title="Lihat Halaman Berita"
                                class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425]"
                            >
                                <ExternalLink class="w-3.5 h-3.5" />
                            </a>
                            <button
                                type="button"
                                :disabled="togglingId === art.id"
                                class="px-2.5 py-1.5 rounded-sm text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 text-slate-700 cursor-pointer disabled:opacity-50"
                                @click="handleToggle(art)"
                            >
                                <Loader2 v-if="togglingId === art.id" class="w-3 h-3 animate-spin" />
                                <span v-else>{{ art.is_published ? 'Draft' : 'Terbitkan' }}</span>
                            </button>
                            <button
                                type="button"
                                title="Ubah"
                                class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                @click="startEdit(art)"
                            >
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button
                                type="button"
                                title="Hapus"
                                class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                @click="handleDelete(art)"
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

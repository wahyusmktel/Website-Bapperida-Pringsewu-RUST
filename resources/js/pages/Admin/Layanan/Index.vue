<script setup lang="ts">
import { ref } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Save,
    Loader2,
    ExternalLink,
    Plus,
    Trash2,
    Upload,
    ArrowUp,
    ArrowDown,
    Eye,
    EyeOff,
} from 'lucide-vue-next';

interface ServiceWidgetItem {
    id: string;
    enabled: boolean;
    theme: string;
    badge: string;
    brand_title: string;
    brand_subtitle: string;
    icon_path: string;
    icon_full_logo: boolean;
    title: string;
    description: string;
    point_1: string;
    point_2: string;
    url: string;
    url_label: string;
    button_label: string;
    is_external: boolean;
    show_live_ikm_score: boolean;
}

interface ServicePageConfig {
    eyebrow: string;
    title: string;
    description: string;
    items: ServiceWidgetItem[];
}

interface Props {
    config: ServicePageConfig;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Layanan & Audit' },
    { label: 'Halaman Layanan' },
];

const uploadingIndex = ref<number | null>(null);

const form = useForm<ServicePageConfig>({
    eyebrow: props.config.eyebrow,
    title: props.config.title,
    description: props.config.description,
    items: props.config.items.map((item) => ({ ...item })),
});

const themeOptions = [
    { value: 'emerald', label: 'Hijau BAPPERIDA (#024425)' },
    { value: 'rose', label: 'Merah SP4N-LAPOR! (#D13630)' },
    { value: 'blue', label: 'Biru Layanan (#1D4ED8)' },
    { value: 'amber', label: 'Emas / Amber (#B45309)' },
];

const addService = () => {
    form.items.push({
        id: `layanan-${Date.now()}`,
        enabled: true,
        theme: 'emerald',
        badge: 'Layanan Publik',
        brand_title: 'Layanan Baru',
        brand_subtitle: 'BAPPERIDA Pringsewu',
        icon_path: '/images/logo_pringsewu.png',
        icon_full_logo: false,
        title: '',
        description: '',
        point_1: '',
        point_2: '',
        url: 'https://',
        url_label: '',
        button_label: 'Buka Layanan',
        is_external: true,
        show_live_ikm_score: false,
    });
    notify.info('Layanan Baru Ditambahkan', 'Lengkapi detail layanan di bagian bawah lalu klik Simpan Perubahan.');
};

const moveItem = (index: number, delta: number) => {
    const target = index + delta;
    if (target < 0 || target >= form.items.length) return;
    const copy = [...form.items];
    const [moved] = copy.splice(index, 1);
    copy.splice(target, 0, moved);
    form.items = copy;
};

const removeItem = async (index: number) => {
    if (form.items.length <= 1) {
        notify.error('Minimal 1 Layanan', 'Halaman layanan harus memiliki minimal satu kartu layanan.');
        return;
    }
    const item = form.items[index];
    const ok = await confirmAction({
        title: 'Hapus Widget Layanan?',
        text: `Widget "${item.title || 'Layanan Baru'}" akan dihapus dari daftar (klik Simpan Perubahan untuk menerapkan).`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    form.items.splice(index, 1);
    notify.info('Dihapus dari Daftar', 'Klik tombol Simpan Perubahan untuk menyimpan ke database.');
};

const getCsrfToken = (): string => {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const onUploadIcon = async (index: number, e: Event) => {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    if (!['image/png', 'image/jpeg', 'image/webp'].includes(file.type)) {
        notify.error('Format Tidak Valid', 'Gunakan gambar PNG, JPG, atau WebP.');
        input.value = '';
        return;
    }
    if (file.size > 2 * 1024 * 1024) {
        notify.error('Ukuran Terlalu Besar', 'Maksimal ukuran ikon/logo adalah 2 MB.');
        input.value = '';
        return;
    }

    uploadingIndex.value = index;
    try {
        const fd = new FormData();
        fd.append('icon_file', file);
        const res = await fetch('/admin/layanan/halaman/upload-icon', {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'X-XSRF-TOKEN': getCsrfToken(),
            },
            credentials: 'same-origin',
            body: fd,
        });
        const data = await res.json();
        if (!res.ok || !data.icon_path) {
            throw new Error(data.message || 'Gagal mengunggah ikon.');
        }
        form.items[index].icon_path = data.icon_path;
        notify.success('Ikon Terunggah', 'Ikon layanan berhasil diunggah. Klik Simpan Perubahan untuk menyimpan.');
    } catch (err: any) {
        notify.error('Gagal Unggah', err?.message || 'Terjadi kesalahan saat mengunggah gambar.');
    } finally {
        uploadingIndex.value = null;
        input.value = '';
    }
};

const submit = () => {
    if (form.processing) return;
    const emptyTitle = form.items.find((i) => !i.title.trim());
    if (emptyTitle) {
        notify.error('Judul Wajib Diisi', 'Pastikan setiap widget layanan memiliki Judul Kartu.');
        return;
    }
    form.post('/admin/layanan/halaman', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Tersimpan', 'Daftar dan pengaturan Halaman Layanan (/layanan) berhasil diperbarui.');
        },
        onError: () => {
            notify.error('Gagal Menyimpan', 'Periksa kembali isian formulir Anda.');
        },
    });
};
</script>

<template>
    <Head title="CMS Halaman Layanan - Admin BAPPERIDA" />

    <AdminLayout title="CMS Halaman Layanan" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h1 class="text-xl font-extrabold text-slate-900">Pengaturan Halaman Layanan</h1>
                    <p class="text-xs text-slate-500 mt-1">
                        Kelola header serta daftar widget layanan publik pada halaman <code class="text-[#024425] font-semibold">/layanan</code>. Anda dapat menambah layanan baru kapan saja.
                    </p>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <button
                        type="button"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-emerald-200 bg-emerald-50 hover:bg-emerald-100 text-[#024425] text-xs font-bold transition-colors cursor-pointer"
                        @click="addService"
                    >
                        <Plus class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Tambah Layanan</span>
                    </button>
                    <a
                        href="/layanan"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-slate-700 text-xs font-bold transition-colors"
                    >
                        <ExternalLink class="w-3.5 h-3.5" />
                        <span>Lihat /layanan</span>
                    </a>
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] disabled:opacity-60 text-white text-xs font-bold shadow-xs transition-colors cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                        <Save v-else class="w-4 h-4" />
                        <span>{{ form.processing ? 'Menyimpan...' : 'Simpan Perubahan' }}</span>
                    </button>
                </div>
            </div>

            <!-- Section 1: Header Halaman -->
            <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-4">
                <h2 class="text-sm font-extrabold text-[#024425] border-b border-slate-100 pb-2.5">
                    Header Halaman Layanan
                </h2>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="space-y-1.5">
                        <label class="block text-xs font-bold text-slate-700">Label Atas (Eyebrow) *</label>
                        <input
                            v-model="form.eyebrow"
                            type="text"
                            maxlength="140"
                            required
                            class="w-full px-3.5 py-2 rounded-lg border border-slate-300 focus:border-[#006c3a] text-sm outline-none"
                        />
                    </div>
                    <div class="space-y-1.5">
                        <label class="block text-xs font-bold text-slate-700">Judul Utama Halaman *</label>
                        <input
                            v-model="form.title"
                            type="text"
                            maxlength="180"
                            required
                            class="w-full px-3.5 py-2 rounded-lg border border-slate-300 focus:border-[#006c3a] text-sm outline-none"
                        />
                    </div>
                </div>
                <div class="space-y-1.5">
                    <label class="block text-xs font-bold text-slate-700">Deskripsi Singkat *</label>
                    <textarea
                        v-model="form.description"
                        rows="2"
                        maxlength="600"
                        required
                        class="w-full px-3.5 py-2 rounded-lg border border-slate-300 focus:border-[#006c3a] text-sm outline-none"
                    />
                </div>
            </div>

            <!-- Section 2: Daftar Widget Layanan Dinamis -->
            <div class="space-y-4">
                <div class="flex items-center justify-between">
                    <h2 class="text-sm font-extrabold text-slate-900">
                        Daftar Widget Layanan ({{ form.items.length }})
                    </h2>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1.5 text-xs font-bold text-[#006c3a] hover:text-[#024425] cursor-pointer"
                        @click="addService"
                    >
                        <Plus class="w-4 h-4" />
                        <span>Tambah Layanan Baru</span>
                    </button>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    <div
                        v-for="(item, idx) in form.items"
                        :key="item.id || idx"
                        class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-4"
                        :class="{ 'opacity-65': !item.enabled }"
                    >
                        <!-- Card Top Bar -->
                        <div class="flex items-center justify-between gap-2 border-b border-slate-100 pb-3">
                            <div class="flex items-center gap-2 min-w-0">
                                <span class="w-6 h-6 rounded-md bg-emerald-50 text-[#024425] text-xs font-extrabold flex items-center justify-center shrink-0">
                                    {{ idx + 1 }}
                                </span>
                                <h3 class="text-sm font-extrabold text-slate-900 truncate">
                                    {{ item.title || 'Layanan Baru' }}
                                </h3>
                            </div>
                            <div class="flex items-center gap-1 shrink-0">
                                <button
                                    type="button"
                                    title="Geser ke atas"
                                    :disabled="idx === 0"
                                    class="p-1.5 rounded-md border border-slate-200 text-slate-600 hover:bg-slate-50 disabled:opacity-35 cursor-pointer"
                                    @click="moveItem(idx, -1)"
                                >
                                    <ArrowUp class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    title="Geser ke bawah"
                                    :disabled="idx === form.items.length - 1"
                                    class="p-1.5 rounded-md border border-slate-200 text-slate-600 hover:bg-slate-50 disabled:opacity-35 cursor-pointer"
                                    @click="moveItem(idx, 1)"
                                >
                                    <ArrowDown class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    :title="item.enabled ? 'Sembunyikan' : 'Tampilkan'"
                                    class="p-1.5 rounded-md border border-slate-200 hover:bg-slate-50 cursor-pointer"
                                    :class="item.enabled ? 'text-[#006c3a]' : 'text-slate-400'"
                                    @click="item.enabled = !item.enabled"
                                >
                                    <Eye v-if="item.enabled" class="w-3.5 h-3.5" />
                                    <EyeOff v-else class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    title="Hapus layanan"
                                    class="p-1.5 rounded-md border border-rose-200 text-rose-600 hover:bg-rose-50 cursor-pointer"
                                    @click="removeItem(idx)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </div>

                        <!-- Icon / Logo Upload Row -->
                        <div class="flex items-center gap-4 p-3 rounded-lg bg-slate-50 border border-slate-200/80">
                            <div class="h-14 w-20 rounded-lg bg-white border border-slate-200 flex items-center justify-center p-1.5 shrink-0">
                                <img
                                    :src="item.icon_path || '/images/logo_pringsewu.png'"
                                    alt="Ikon Layanan"
                                    class="max-h-full max-w-full object-contain"
                                />
                            </div>
                            <div class="flex-1 min-w-0 space-y-1.5">
                                <div class="flex flex-wrap items-center gap-2">
                                    <label class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-md bg-white border border-slate-300 hover:bg-slate-50 text-[11px] font-bold text-slate-700 cursor-pointer">
                                        <Loader2 v-if="uploadingIndex === idx" class="w-3.5 h-3.5 animate-spin text-[#006c3a]" />
                                        <Upload v-else class="w-3.5 h-3.5 text-[#006c3a]" />
                                        <span>{{ uploadingIndex === idx ? 'Mengunggah...' : 'Unggah Ikon/Logo' }}</span>
                                        <input
                                            type="file"
                                            accept="image/png,image/jpeg,image/webp"
                                            class="hidden"
                                            @change="onUploadIcon(idx, $event)"
                                        />
                                    </label>
                                    <label class="inline-flex items-center gap-1.5 text-[11px] font-semibold text-slate-600 cursor-pointer">
                                        <input v-model="item.icon_full_logo" type="checkbox" class="rounded accent-[#024425]" />
                                        <span>Logo Lebar Penuh (tanpa teks samping)</span>
                                    </label>
                                </div>
                                <p class="text-[10px] text-slate-400 truncate font-mono">{{ item.icon_path }}</p>
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Judul Kartu *</label>
                                <input v-model="item.title" type="text" required placeholder="Contoh: Pengaduan SP4N-LAPOR!" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Label Badge Atas</label>
                                <input v-model="item.badge" type="text" placeholder="Contoh: Kanal Resmi" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                            <div class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Tema Warna</label>
                                <select v-model="item.theme" class="w-full px-2.5 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a] bg-white">
                                    <option v-for="t in themeOptions" :key="t.value" :value="t.value">{{ t.label }}</option>
                                </select>
                            </div>
                            <div v-if="!item.icon_full_logo" class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Teks Brand Ikon</label>
                                <input v-model="item.brand_title" type="text" placeholder="Contoh: IKM" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div v-if="!item.icon_full_logo" class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Sub-Brand Ikon</label>
                                <input v-model="item.brand_subtitle" type="text" placeholder="BAPPERIDA Pringsewu" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div class="space-y-1">
                            <label class="block text-xs font-bold text-slate-700">Deskripsi Layanan</label>
                            <textarea v-model="item.description" rows="2" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Poin Keunggulan 1 (Opsional)</label>
                                <input v-model="item.point_1" type="text" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Poin Keunggulan 2 (Opsional)</label>
                                <input v-model="item.point_2" type="text" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                            <div class="space-y-1 sm:col-span-2">
                                <label class="block text-xs font-bold text-slate-700">URL Tujuan *</label>
                                <input v-model="item.url" type="text" required placeholder="https://... atau /rute-internal" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                            </div>
                            <div class="space-y-1">
                                <label class="block text-xs font-bold text-slate-700">Teks Tombol</label>
                                <input v-model="item.button_label" type="text" placeholder="Buka Layanan" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div class="flex flex-wrap items-center gap-4 pt-1 text-xs">
                            <label class="inline-flex items-center gap-1.5 font-semibold text-slate-600 cursor-pointer">
                                <input v-model="item.is_external" type="checkbox" class="rounded accent-[#024425]" />
                                <span>Buka di Tab Baru (Eksternal)</span>
                            </label>
                            <label class="inline-flex items-center gap-1.5 font-semibold text-[#024425] cursor-pointer">
                                <input v-model="item.show_live_ikm_score" type="checkbox" class="rounded accent-[#024425]" />
                                <span>Tampilkan Skor IKM Live</span>
                            </label>
                        </div>
                    </div>
                </div>
            </div>
        </form>
    </AdminLayout>
</template>

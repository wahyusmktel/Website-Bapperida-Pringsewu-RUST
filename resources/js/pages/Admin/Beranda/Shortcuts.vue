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
    Upload,
    X,
    ExternalLink,
    CheckCircle2,
    PauseCircle,
} from 'lucide-vue-next';

interface ShortcutItem {
    id: string;
    title: string;
    subtitle: string | null;
    icon_path: string;
    link_url: string;
    open_in_new_tab: boolean;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    shortcuts: ShortcutItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Menu Shortcut' },
];

const presetIcons = [
    { label: 'Capaian', path: '/images/shortcuts/01-capaian-pembangunan.png' },
    { label: 'Prioritas Daerah', path: '/images/shortcuts/02-prioritas-daerah.png' },
    { label: 'Prioritas Nasional', path: '/images/shortcuts/03-prioritas-nasional.png' },
    { label: 'Potensi Daerah', path: '/images/shortcuts/04-potensi-daerah.png' },
    { label: 'SDGs', path: '/images/shortcuts/05-sdgs.png' },
    { label: 'Stunting', path: '/images/shortcuts/06-stunting.png' },
    { label: 'SPM', path: '/images/shortcuts/07-spm.png' },
    { label: 'Kemiskinan', path: '/images/shortcuts/08-kemiskinan.png' },
    { label: 'IKM', path: '/images/shortcuts/09-ikm.png' },
    { label: 'GIS', path: '/images/shortcuts/10-gis.png' },
    { label: 'Riset & Inovasi', path: '/images/shortcuts/11-riset-inovasi.png' },
    { label: 'Swara', path: '/images/shortcuts/12-swara-bapperida.png' },
    { label: 'E-Musrenbang', path: '/images/shortcuts/13-e-musrenbang.png' },
    { label: 'Jurnal', path: '/images/shortcuts/14-jurnal.png' },
    { label: 'Satu Data', path: '/images/shortcuts/15-satu-data-pringsewu.png' },
    { label: 'GIS Spasial', path: '/images/shortcuts/16-gis-spasial.png' },
];

const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const previewIconUrl = ref<string>('/images/shortcuts/01-capaian-pembangunan.png');
const fileInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    title: '',
    subtitle: '',
    link_url: '',
    preset_icon: '/images/shortcuts/01-capaian-pembangunan.png',
    open_in_new_tab: false,
    sort_order: (props.shortcuts?.length ?? 0) + 1,
    is_active: true,
    icon_file: null as File | null,
});

const activeCount = computed(() => props.shortcuts.filter((s) => s.is_active).length);

const selectPreset = (path: string) => {
    form.preset_icon = path;
    form.icon_file = null;
    previewIconUrl.value = path;
    if (fileInputRef.value) fileInputRef.value.value = '';
    form.clearErrors('icon_file');
};

const handleIconUpload = (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    const allowed = ['image/png', 'image/jpeg', 'image/webp'];
    if (!allowed.includes(file.type)) {
        notify.error('Format Ikon Ditolak', 'Hanya gambar PNG, JPG, atau WebP yang diperbolehkan.');
        input.value = '';
        return;
    }

    if (file.size > 2 * 1024 * 1024) {
        notify.error('Ukuran Ikon Terlalu Besar', 'Ukuran ikon maksimal 2 MB.');
        input.value = '';
        return;
    }

    form.icon_file = file;
    form.preset_icon = '';
    previewIconUrl.value = URL.createObjectURL(file);
    form.clearErrors('icon_file');
};

const startEdit = (item: ShortcutItem) => {
    editingId.value = item.id;
    form.title = item.title;
    form.subtitle = item.subtitle ?? '';
    form.link_url = item.link_url;
    form.preset_icon = item.icon_path;
    form.open_in_new_tab = item.open_in_new_tab;
    form.sort_order = item.sort_order;
    form.is_active = item.is_active;
    form.icon_file = null;
    previewIconUrl.value = item.icon_path;
    if (fileInputRef.value) fileInputRef.value.value = '';
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.preset_icon = '/images/shortcuts/01-capaian-pembangunan.png';
    form.sort_order = (props.shortcuts?.length ?? 0) + 1;
    form.is_active = true;
    form.icon_file = null;
    previewIconUrl.value = '/images/shortcuts/01-capaian-pembangunan.png';
    if (fileInputRef.value) fileInputRef.value.value = '';
    form.clearErrors();
};

const submit = () => {
    if (form.processing) return;

    const url = editingId.value
        ? `/admin/beranda/shortcut/${editingId.value}`
        : '/admin/beranda/shortcut';

    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Shortcut Diperbarui' : 'Shortcut Ditambahkan',
                'Menu shortcut beranda telah diperbarui di halaman publik.'
            );
            cancelEdit();
        },
        onError: (errors) => {
            const msg = Object.values(errors)[0] || 'Periksa kembali input Anda.';
            notify.error('Gagal Menyimpan', msg);
        },
    });
};

const handleToggle = (item: ShortcutItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;

    router.patch(
        `/admin/beranda/shortcut/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.info(
                    item.is_active ? 'Shortcut Dinonaktifkan' : 'Shortcut Diaktifkan',
                    `Menu "${item.title}" berhasil ${item.is_active ? 'disembunyikan' : 'ditampilkan'}.`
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

const handleDelete = async (item: ShortcutItem) => {
    const confirmed = await confirmAction({
        title: 'Hapus Menu Shortcut?',
        text: `Menu shortcut "${item.title}" akan dihapus dari beranda.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });

    if (!confirmed) return;

    router.delete(`/admin/beranda/shortcut/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Shortcut Dihapus', 'Menu shortcut telah dihapus dari daftar aktif.');
            if (editingId.value === item.id) cancelEdit();
        },
        onError: () => {
            notify.error('Gagal Menghapus', 'Terjadi kendala saat menghapus shortcut.');
        },
    });
};
</script>

<template>
    <Head title="Menu Shortcut - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Menu Shortcut (16 Ikon)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Menu Shortcut Beranda
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Atur tautan cepat layanan & aplikasi unggulan di bawah Hero Slider lengkap dengan ikon modern resmi.
                    </p>
                </div>
                <div class="text-xs font-semibold text-slate-500">
                    Aktif: <span class="font-extrabold text-[#024425]">{{ activeCount }}</span> dari {{ shortcuts.length }} menu
                </div>
            </div>

            <!-- ADD / EDIT FORM -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Menu Shortcut' : 'Tambah Menu Shortcut Baru' }}</span>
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
                    <!-- Left: Icon Picker & Custom Upload -->
                    <div class="lg:col-span-5 space-y-4">
                        <div class="flex items-center gap-4 p-3.5 rounded-md border border-slate-200 bg-slate-50/70">
                            <div class="w-16 h-16 rounded-md bg-white border border-slate-200 flex items-center justify-center shrink-0 p-2">
                                <img
                                    :src="previewIconUrl"
                                    alt="Pratinjau Ikon"
                                    class="w-full h-full object-contain"
                                />
                            </div>
                            <div class="min-w-0 flex-1 space-y-1.5">
                                <span class="block text-xs font-bold text-[#024425]">
                                    Ikon Aktif Terpilih
                                </span>
                                <p class="text-[11px] text-slate-500 leading-snug">
                                    Pilih dari 16 paket ikon resmi di bawah atau unggah PNG/WebP kustom (maks. 2 MB).
                                </p>
                                <label
                                    for="shortcut_icon_upload"
                                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold transition-colors cursor-pointer"
                                >
                                    <Upload class="w-3 h-3" />
                                    <span>Unggah Ikon Kustom</span>
                                </label>
                                <input
                                    id="shortcut_icon_upload"
                                    ref="fileInputRef"
                                    type="file"
                                    accept="image/png,image/jpeg,image/webp"
                                    class="hidden"
                                    @change="handleIconUpload"
                                />
                            </div>
                        </div>

                        <p v-if="form.errors.icon_file" class="text-xs text-rose-600 font-medium">
                            {{ form.errors.icon_file }}
                        </p>

                        <!-- 16 Preset Icons Gallery -->
                        <div class="space-y-1.5">
                            <span class="block text-[11px] font-bold text-slate-600">
                                Galeri 16 Ikon Resmi (#024425 & #006c3a)
                            </span>
                            <div class="grid grid-cols-8 gap-1.5">
                                <button
                                    v-for="preset in presetIcons"
                                    :key="preset.path"
                                    type="button"
                                    :title="preset.label"
                                    :class="[
                                        form.preset_icon === preset.path && !form.icon_file
                                            ? 'border-[#024425] bg-emerald-50 ring-2 ring-[#006c3a]/30'
                                            : 'border-slate-200 bg-white hover:border-[#006c3a]/50',
                                        'aspect-square p-1 rounded-sm border flex items-center justify-center transition-all cursor-pointer',
                                    ]"
                                    @click="selectPreset(preset.path)"
                                >
                                    <img :src="preset.path" :alt="preset.label" class="w-full h-full object-contain" />
                                </button>
                            </div>
                        </div>
                    </div>

                    <!-- Right: Details Form -->
                    <div class="lg:col-span-7 space-y-4">
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div>
                                <label for="shortcut_title" class="block text-xs font-bold text-slate-700 mb-1">
                                    Nama Menu Shortcut <span class="text-rose-600">*</span>
                                </label>
                                <input
                                    id="shortcut_title"
                                    v-model="form.title"
                                    type="text"
                                    required
                                    maxlength="120"
                                    placeholder="Contoh: Capaian Pembangunan"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                                <p v-if="form.errors.title" class="text-xs text-rose-600 mt-1 font-medium">
                                    {{ form.errors.title }}
                                </p>
                            </div>

                            <div>
                                <label for="shortcut_link" class="block text-xs font-bold text-slate-700 mb-1">
                                    Tautan Tujuan <span class="text-rose-600">*</span>
                                </label>
                                <input
                                    id="shortcut_link"
                                    v-model="form.link_url"
                                    type="text"
                                    required
                                    maxlength="500"
                                    placeholder="/dokumen/perencanaan atau https://..."
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-mono text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                                <p v-if="form.errors.link_url" class="text-xs text-rose-600 mt-1 font-medium">
                                    {{ form.errors.link_url }}
                                </p>
                            </div>
                        </div>

                        <div>
                            <label for="shortcut_subtitle" class="block text-xs font-bold text-slate-700 mb-1">
                                Keterangan Singkat / Tooltip (Opsional)
                            </label>
                            <input
                                id="shortcut_subtitle"
                                v-model="form.subtitle"
                                type="text"
                                maxlength="200"
                                placeholder="Keterangan singkat saat kursor diarahkan ke ikon..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                        </div>

                        <div class="flex flex-wrap items-end justify-between gap-4 pt-2 border-t border-slate-100">
                            <div class="flex flex-wrap items-center gap-3">
                                <div class="w-24">
                                    <label for="shortcut_order" class="block text-[11px] font-bold text-slate-700 mb-1">
                                        Urutan
                                    </label>
                                    <input
                                        id="shortcut_order"
                                        v-model.number="form.sort_order"
                                        type="number"
                                        min="0"
                                        max="9999"
                                        class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-900 outline-none focus:border-[#006c3a]"
                                    />
                                </div>

                                <label class="flex items-center gap-2 px-3 py-2 rounded-md border border-slate-300 bg-slate-50 cursor-pointer mt-5">
                                    <input v-model="form.open_in_new_tab" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span class="text-xs font-semibold text-slate-700">Buka tab baru</span>
                                </label>

                                <label class="flex items-center gap-2 px-3 py-2 rounded-md border border-slate-300 bg-slate-50 cursor-pointer mt-5">
                                    <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span class="text-xs font-semibold text-slate-700">
                                        {{ form.is_active ? 'Aktif' : 'Draft' }}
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
                                            ? 'Menyimpan...'
                                            : editingId
                                              ? 'Simpan Perubahan'
                                              : 'Tambah Shortcut'
                                    }}
                                </span>
                            </button>
                        </div>
                    </div>
                </form>
            </section>

            <!-- EXISTING SHORTCUTS GRID -->
            <section class="space-y-3">
                <h3 class="text-sm font-bold text-[#024425]">
                    Daftar Menu Shortcut ({{ shortcuts.length }})
                </h3>

                <div v-if="shortcuts.length === 0" class="bg-white rounded-md border border-slate-200 p-10 text-center text-xs text-slate-500">
                    Belum ada menu shortcut terdaftar.
                </div>

                <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                    <article
                        v-for="item in shortcuts"
                        :key="item.id"
                        :class="[
                            editingId === item.id ? 'ring-2 ring-[#006c3a] border-[#006c3a]' : 'border-slate-200/90',
                            'bg-white rounded-md border p-4 shadow-2xs flex flex-col justify-between gap-3',
                        ]"
                    >
                        <div class="flex items-start gap-3">
                            <div class="w-12 h-12 rounded-md bg-emerald-50/60 border border-slate-200/80 p-1.5 flex items-center justify-center shrink-0">
                                <img :src="item.icon_path" :alt="item.title" class="w-full h-full object-contain" />
                            </div>
                            <div class="min-w-0 flex-1">
                                <div class="flex items-center gap-1.5">
                                    <span class="text-[10px] font-extrabold text-[#024425] bg-slate-100 px-1.5 py-0.5 rounded-xs tabular-nums">
                                        #{{ item.sort_order }}
                                    </span>
                                    <span
                                        :class="[
                                            item.is_active
                                                ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                : 'bg-slate-100 text-slate-500 border-slate-200',
                                            'inline-flex items-center gap-0.5 px-1.5 py-0.5 rounded-xs text-[10px] font-bold border',
                                        ]"
                                    >
                                        <CheckCircle2 v-if="item.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ item.is_active ? 'Aktif' : 'Nonaktif' }}</span>
                                    </span>
                                </div>
                                <h4 class="text-xs font-extrabold text-slate-900 mt-1 truncate">
                                    {{ item.title }}
                                </h4>
                                <p class="text-[10px] font-mono text-slate-500 truncate mt-0.5 flex items-center gap-1">
                                    <span class="truncate">{{ item.link_url }}</span>
                                    <ExternalLink v-if="item.open_in_new_tab" class="w-2.5 h-2.5 shrink-0 text-[#006c3a]" />
                                </p>
                            </div>
                        </div>

                        <div class="flex items-center justify-between gap-1.5 pt-2.5 border-t border-slate-100">
                            <button
                                type="button"
                                :disabled="togglingId === item.id"
                                class="px-2 py-1 rounded-sm text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 text-slate-700 transition-colors cursor-pointer disabled:opacity-50"
                                @click="handleToggle(item)"
                            >
                                <Loader2 v-if="togglingId === item.id" class="w-3 h-3 animate-spin" />
                                <span v-else>{{ item.is_active ? 'Nonaktifkan' : 'Aktifkan' }}</span>
                            </button>

                            <div class="flex items-center gap-1">
                                <button
                                    type="button"
                                    title="Ubah"
                                    class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] transition-colors cursor-pointer"
                                    @click="startEdit(item)"
                                >
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    title="Hapus"
                                    class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 transition-colors cursor-pointer"
                                    @click="handleDelete(item)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </div>
                    </article>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>

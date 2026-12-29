<script setup lang="ts">
import { ref } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    Image as ImageIcon,
    Save,
    Loader2,
    Upload,
    RotateCcw,
    Eye,
    X,
    ExternalLink,
} from 'lucide-vue-next';

interface PopupSettings {
    data_request_popup_enabled: boolean;
    data_request_popup_title: string;
    data_request_popup_subtitle: string;
    data_request_popup_image_path: string;
    data_request_popup_link_url: string | null;
}

interface Props {
    settings: PopupSettings;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Layanan & Audit' },
    { label: 'Popup Pengajuan Data' },
];

const fileInputRef = ref<HTMLInputElement | null>(null);
const previewUrl = ref<string>(
    props.settings.data_request_popup_image_path || '/images/layanan/alur-ppid-pringsewu.jpg'
);
const showLivePreview = ref(false);

const form = useForm({
    data_request_popup_enabled: props.settings.data_request_popup_enabled ?? true,
    data_request_popup_title: props.settings.data_request_popup_title || 'Alur Permohonan Informasi Publik',
    data_request_popup_subtitle:
        props.settings.data_request_popup_subtitle || 'PPID Kabupaten Pringsewu — Hotline 0729 7330063',
    data_request_popup_link_url: props.settings.data_request_popup_link_url || '',
    reset_image: false,
    image_file: null as File | null,
});

const onSelectImage = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.error('Format Tidak Valid', 'Gunakan gambar JPG, PNG, atau WebP.');
        return;
    }
    if (file.size > 5 * 1024 * 1024) {
        notify.error('Ukuran Terlalu Besar', 'Ukuran maksimal gambar popup adalah 5 MB.');
        return;
    }
    form.image_file = file;
    form.reset_image = false;
    previewUrl.value = URL.createObjectURL(file);
};

const resetToDefaultImage = () => {
    form.image_file = null;
    form.reset_image = true;
    if (fileInputRef.value) fileInputRef.value.value = '';
    previewUrl.value = '/images/layanan/alur-ppid-pringsewu.jpg';
    notify.info('Reset Gambar', 'Gambar akan dikembalikan ke infografis standar Alur PPID saat disimpan.');
};

const submit = () => {
    if (form.processing) return;
    form.post('/admin/pengajuan-data/popup', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            form.image_file = null;
            form.reset_image = false;
            if (fileInputRef.value) fileInputRef.value.value = '';
            notify.success('Tersimpan', 'Pengaturan Popup Halaman Pengajuan Data berhasil diperbarui.');
        },
        onError: () => {
            notify.error('Gagal Menyimpan', 'Periksa kembali isian formulir dan format gambar.');
        },
    });
};
</script>

<template>
    <Head title="Pengaturan Popup Pengajuan Data - Admin BAPPERIDA" />

    <AdminLayout title="Popup Pengajuan Data" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h1 class="text-xl font-extrabold text-slate-900">
                        Pengaturan Popup Halaman Pengajuan Data
                    </h1>
                    <p class="text-xs text-slate-500 mt-1">
                        Kelola gambar infografis, judul, dan status aktif popup yang tampil otomatis saat pengunjung membuka halaman <code class="text-[#024425] font-semibold">/pengajuan-data</code>.
                    </p>
                </div>
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-emerald-200 bg-emerald-50 hover:bg-emerald-100 text-[#024425] text-xs font-bold transition-colors cursor-pointer"
                        @click="showLivePreview = true"
                    >
                        <Eye class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Simulasi Popup</span>
                    </button>
                    <a
                        href="/pengajuan-data"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-slate-700 text-xs font-bold transition-colors"
                    >
                        <ExternalLink class="w-3.5 h-3.5" />
                        <span>Lihat Halaman</span>
                    </a>
                </div>
            </div>

            <form @submit.prevent="submit" class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Left: Form Controls -->
                <div class="lg:col-span-7 bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-5">
                    <div class="flex items-center justify-between p-4 rounded-xl bg-slate-50 border border-slate-200/80">
                        <div>
                            <span class="block text-sm font-bold text-slate-900">Aktifkan Popup Otomatis</span>
                            <span class="block text-xs text-slate-500">
                                Jika aktif, popup akan otomatis muncul setiap kali pengunjung membuka halaman Pengajuan Data.
                            </span>
                        </div>
                        <label class="relative inline-flex items-center cursor-pointer shrink-0">
                            <input
                                v-model="form.data_request_popup_enabled"
                                type="checkbox"
                                class="sr-only peer"
                            />
                            <div class="w-11 h-6 bg-slate-300 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-[#024425]" />
                        </label>
                    </div>

                    <div class="space-y-1.5">
                        <label class="block text-xs font-bold text-slate-700">Judul Header Popup</label>
                        <input
                            v-model="form.data_request_popup_title"
                            type="text"
                            maxlength="140"
                            placeholder="Alur Permohonan Informasi Publik"
                            class="w-full px-3.5 py-2.5 rounded-lg border border-slate-300 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 text-sm outline-none"
                        />
                    </div>

                    <div class="space-y-1.5">
                        <label class="block text-xs font-bold text-slate-700">Subjudul / Informasi Singkat</label>
                        <input
                            v-model="form.data_request_popup_subtitle"
                            type="text"
                            maxlength="200"
                            placeholder="PPID Kabupaten Pringsewu — Hotline 0729 7330063"
                            class="w-full px-3.5 py-2.5 rounded-lg border border-slate-300 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 text-sm outline-none"
                        />
                    </div>

                    <div class="space-y-1.5">
                        <label class="block text-xs font-bold text-slate-700">
                            Tautan Klik Gambar <span class="text-slate-400 font-normal">(Opsional)</span>
                        </label>
                        <input
                            v-model="form.data_request_popup_link_url"
                            type="text"
                            maxlength="300"
                            placeholder="https://ppid.pringsewukab.go.id/"
                            class="w-full px-3.5 py-2.5 rounded-lg border border-slate-300 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 text-sm outline-none"
                        />
                        <p class="text-[11px] text-slate-500">
                            Kosongkan jika gambar popup tidak perlu diarahkan ke tautan tertentu saat diklik.
                        </p>
                    </div>

                    <div class="space-y-2">
                        <label class="block text-xs font-bold text-slate-700">
                            Unggah Gambar Popup Baru (JPG / PNG / WebP, Maks 5 MB)
                        </label>
                        <div class="flex flex-wrap items-center gap-2.5">
                            <input
                                ref="fileInputRef"
                                type="file"
                                accept="image/jpeg,image/png,image/webp"
                                class="hidden"
                                @change="onSelectImage"
                            />
                            <button
                                type="button"
                                class="inline-flex items-center gap-2 px-4 py-2 rounded-lg border border-slate-300 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700 cursor-pointer"
                                @click="fileInputRef?.click()"
                            >
                                <Upload class="w-3.5 h-3.5 text-[#006c3a]" />
                                <span>Pilih Gambar Infografis</span>
                            </button>
                            <button
                                type="button"
                                class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 text-xs font-semibold text-slate-600 cursor-pointer"
                                @click="resetToDefaultImage"
                            >
                                <RotateCcw class="w-3.5 h-3.5" />
                                <span>Kembalikan Gambar Standar PPID</span>
                            </button>
                        </div>
                        <p v-if="form.errors.image_file" class="text-xs text-rose-600 font-medium">
                            {{ form.errors.image_file }}
                        </p>
                    </div>

                    <div class="pt-4 border-t border-slate-100 flex justify-end">
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="inline-flex items-center gap-2 px-5 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] disabled:opacity-60 text-white text-xs font-bold shadow-xs transition-colors cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                            <Save v-else class="w-4 h-4" />
                            <span>{{ form.processing ? 'Menyimpan...' : 'Simpan Pengaturan Popup' }}</span>
                        </button>
                    </div>
                </div>

                <!-- Right: Live Image Preview Card -->
                <div class="lg:col-span-5 bg-white rounded-xl border border-slate-200 shadow-2xs p-5 space-y-3">
                    <div class="flex items-center justify-between">
                        <span class="inline-flex items-center gap-1.5 text-xs font-extrabold text-[#024425]">
                            <ImageIcon class="w-4 h-4 text-[#006c3a]" />
                            Pratinjau Gambar Popup Aktif
                        </span>
                        <span
                            :class="[
                                form.data_request_popup_enabled
                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                    : 'bg-slate-100 text-slate-500 border-slate-200',
                                'text-[10px] font-bold px-2.5 py-0.5 rounded-full border',
                            ]"
                        >
                            {{ form.data_request_popup_enabled ? 'Aktif' : 'Nonaktif' }}
                        </span>
                    </div>

                    <div class="rounded-xl border border-slate-200 bg-slate-50 p-2 overflow-hidden">
                        <img
                            :src="previewUrl"
                            alt="Pratinjau Gambar Popup"
                            class="w-full h-auto max-h-[420px] object-contain mx-auto rounded-lg"
                        />
                    </div>
                </div>
            </form>
        </div>

        <!-- Live Modal Simulation -->
        <Teleport to="body">
            <div
                v-if="showLivePreview"
                class="fixed inset-0 z-[110] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-4"
                @click.self="showLivePreview = false"
            >
                <div class="bg-white rounded-2xl border border-slate-200 shadow-2xl w-full max-w-3xl max-h-[92vh] overflow-hidden flex flex-col">
                    <div class="relative px-5 py-3.5 bg-[#024425] text-white overflow-hidden shrink-0">
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-30 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="relative z-10 flex items-center justify-between gap-4">
                            <div class="min-w-0">
                                <h3 class="text-sm sm:text-base font-extrabold truncate">{{ form.data_request_popup_title }}</h3>
                                <p class="text-[11px] text-emerald-200 truncate">{{ form.data_request_popup_subtitle }}</p>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-lg bg-black/30 hover:bg-black/50 text-white cursor-pointer"
                                @click="showLivePreview = false"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>
                    <div class="flex-1 overflow-y-auto bg-slate-50 p-3 flex items-center justify-center">
                        <img :src="previewUrl" alt="Simulasi Popup" class="w-full h-auto max-h-[72vh] object-contain mx-auto rounded-lg" />
                    </div>
                    <div class="px-5 py-3 bg-white border-t border-slate-100 flex justify-end">
                        <button
                            type="button"
                            class="px-4 py-2 rounded-xl bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="showLivePreview = false"
                        >
                            Tutup Simulasi
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </AdminLayout>
</template>

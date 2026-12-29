<script setup lang="ts">
import { ref } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import SiteLoader from '@/components/SiteLoader.vue';
import { notify } from '@/lib/toast';
import {
    Sparkles,
    Upload,
    Save,
    Loader2,
    RotateCcw,
    Play,
    X,
    CheckCircle2,
    Image as ImageIcon,
} from 'lucide-vue-next';

interface SiteSettingsData {
    loader_enabled: boolean;
    loader_mode: string;
    loader_logo_path: string | null;
    loader_animation: string;
    loader_title: string;
    loader_subtitle: string;
}

interface Props {
    settings: SiteSettingsData;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Loader Animasi Website' },
];

const logoPreview = ref<string | null>(props.settings.loader_logo_path);
const logoInputRef = ref<HTMLInputElement | null>(null);
const showFullscreenDemo = ref(false);

const form = useForm({
    loader_enabled: props.settings.loader_enabled ?? true,
    loader_mode: props.settings.loader_mode || 'elephant_barbell',
    loader_animation: props.settings.loader_animation || 'float',
    loader_title: props.settings.loader_title || 'BAPPERIDA Kabupaten Pringsewu',
    loader_subtitle:
        props.settings.loader_subtitle ||
        'Memuat Portal Perencanaan, Riset & Inovasi Daerah...',
    reset_logo: false,
    logo_file: null as File | null,
});

const animationOptions = [
    { id: 'float', label: 'Melayang Halus (Float)' },
    { id: 'spin_ring', label: 'Cincin Berputar (Spin Ring)' },
    { id: 'pulse', label: 'Denyut Lembut (Pulse)' },
    { id: 'bounce', label: 'Memantul Ringan (Bounce)' },
];

const onSelectLogo = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.size > 2 * 1024 * 1024) {
        notify.error('Ukuran File Terlalu Besar', 'Maksimal ukuran logo animasi adalah 2 MB.');
        return;
    }
    form.logo_file = file;
    form.reset_logo = false;
    form.loader_mode = 'custom_logo';
    logoPreview.value = URL.createObjectURL(file);
};

const resetCustomLogo = () => {
    form.logo_file = null;
    form.reset_logo = true;
    form.loader_mode = 'elephant_barbell';
    logoPreview.value = null;
    if (logoInputRef.value) logoInputRef.value.value = '';
    notify.info('Logo Direset', 'Kembali menggunakan animasi bawaan Gajah Pringsewu Mengangkat Barbel.');
};

const submit = () => {
    if (form.processing) return;
    if (form.loader_mode === 'custom_logo' && !logoPreview.value) {
        notify.warning('Logo Kustom Belum Diunggah', 'Unggah gambar logo terlebih dahulu atau pilih animasi Gajah Pringsewu.');
        return;
    }

    form.post('/admin/beranda/loader', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Pengaturan Loader Disimpan',
                form.loader_enabled
                    ? 'Loader animasi aktif dan akan tampil saat pengunjung memuat portal.'
                    : 'Loader animasi berhasil dinonaktifkan.'
            );
            form.logo_file = null;
            form.reset_logo = false;
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    });
};
</script>

<template>
    <Head title="Loader Animasi Website - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Loader Animasi Website" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div>
                <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                    Kustomisasi Pengalaman Muat Portal
                </span>
                <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                    Pengaturan Loader Animasi Website
                </h2>
                <p class="text-xs text-slate-500 mt-0.5">
                    Aktifkan atau nonaktifkan animasi pembuka saat website dimuat, serta pilih animasi ikonik <strong>Gajah Pringsewu Mengangkat Barbel</strong> atau unggah logo kustom Anda sendiri.
                </p>
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- FORM PENGATURAN (KIRI) -->
                <form
                    @submit.prevent="submit"
                    class="lg:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5"
                >
                    <!-- Saklar Aktif / Nonaktif -->
                    <div class="flex items-center justify-between gap-4 p-4 rounded-sm border border-emerald-200/80 bg-emerald-50/40">
                        <div>
                            <h3 class="text-xs sm:text-sm font-extrabold text-[#024425]">
                                Aktifkan Loader Animasi Saat Memuat Website
                            </h3>
                            <p class="text-[11px] text-slate-600 mt-0.5">
                                Jika dinonaktifkan, pengunjung langsung masuk ke halaman portal tanpa layar loader pembuka.
                            </p>
                        </div>
                        <label class="relative inline-flex items-center cursor-pointer shrink-0">
                            <input v-model="form.loader_enabled" type="checkbox" class="sr-only peer" />
                            <div class="w-11 h-6 bg-slate-300 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-[#024425]" />
                        </label>
                    </div>

                    <!-- Pilihan Mode Animasi Logo -->
                    <div class="space-y-2.5">
                        <label class="block text-xs font-extrabold uppercase tracking-wider text-slate-600">
                            Pilih Jenis Logo Animasi
                        </label>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <button
                                type="button"
                                :class="[
                                    form.loader_mode === 'elephant_barbell'
                                        ? 'border-[#024425] bg-emerald-50/70 ring-2 ring-[#024425]/15'
                                        : 'border-slate-200 bg-white hover:bg-slate-50',
                                    'text-left rounded-md border p-3.5 transition-all cursor-pointer space-y-1',
                                ]"
                                @click="form.loader_mode = 'elephant_barbell'"
                            >
                                <div class="flex items-center justify-between">
                                    <span class="text-xs font-extrabold text-[#024425]">Gajah Pringsewu Barbel</span>
                                    <CheckCircle2 v-if="form.loader_mode === 'elephant_barbell'" class="w-4 h-4 text-[#006c3a]" />
                                </div>
                                <p class="text-[11px] text-slate-500 leading-relaxed">
                                    Animasi vektor ikonik Tugu Gajah Pringsewu mengangkat barbel dengan ornamen Siger Lampung.
                                </p>
                            </button>

                            <button
                                type="button"
                                :class="[
                                    form.loader_mode === 'custom_logo'
                                        ? 'border-[#024425] bg-emerald-50/70 ring-2 ring-[#024425]/15'
                                        : 'border-slate-200 bg-white hover:bg-slate-50',
                                    'text-left rounded-md border p-3.5 transition-all cursor-pointer space-y-1',
                                ]"
                                @click="form.loader_mode = 'custom_logo'"
                            >
                                <div class="flex items-center justify-between">
                                    <span class="text-xs font-extrabold text-[#024425]">Logo Kustom (Unggah)</span>
                                    <CheckCircle2 v-if="form.loader_mode === 'custom_logo'" class="w-4 h-4 text-[#006c3a]" />
                                </div>
                                <p class="text-[11px] text-slate-500 leading-relaxed">
                                    Unggah gambar logo PNG/WebP/GIF/JPG milik instansi atau acara khusus daerah.
                                </p>
                            </button>
                        </div>
                    </div>

                    <!-- Unggah Logo Kustom + Gaya Animasi -->
                    <div
                        v-if="form.loader_mode === 'custom_logo'"
                        class="space-y-4 p-4 rounded-sm bg-slate-50 border border-slate-200/90"
                    >
                        <div class="flex flex-col sm:flex-row sm:items-center gap-4">
                            <div class="w-20 h-20 rounded-sm border border-dashed border-slate-300 bg-white flex items-center justify-center overflow-hidden shrink-0">
                                <img v-if="logoPreview" :src="logoPreview" alt="Logo Kustom" class="max-w-16 max-h-16 object-contain" />
                                <ImageIcon v-else class="w-6 h-6 text-slate-400" />
                            </div>
                            <div class="space-y-1.5">
                                <span class="block text-xs font-bold text-slate-800">
                                    Unggah Logo Animasi Kustom (PNG Transparan / WebP / GIF / JPG — Maks 2 MB)
                                </span>
                                <div class="flex flex-wrap items-center gap-2">
                                    <label
                                        for="loader_logo_upload"
                                        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors"
                                    >
                                        <Upload class="w-3.5 h-3.5" />
                                        <span>{{ logoPreview ? 'Ganti Logo' : 'Pilih File Logo' }}</span>
                                    </label>
                                    <button
                                        v-if="logoPreview"
                                        type="button"
                                        class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white hover:bg-rose-50 hover:text-rose-700 text-slate-600 text-xs font-semibold cursor-pointer"
                                        @click="resetCustomLogo"
                                    >
                                        <RotateCcw class="w-3 h-3" />
                                        <span>Reset ke Gajah Barbel</span>
                                    </button>
                                </div>
                                <input
                                    id="loader_logo_upload"
                                    ref="logoInputRef"
                                    type="file"
                                    accept="image/png,image/webp,image/gif,image/jpeg"
                                    class="hidden"
                                    @change="onSelectLogo"
                                />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Gaya Animasi Logo Kustom</label>
                            <select
                                v-model="form.loader_animation"
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                            >
                                <option v-for="opt in animationOptions" :key="opt.id" :value="opt.id">
                                    {{ opt.label }}
                                </option>
                            </select>
                        </div>
                    </div>

                    <!-- Teks Judul & Subjudul Loader -->
                    <div class="grid grid-cols-1 gap-4">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Utama Loader</label>
                            <input
                                v-model="form.loader_title"
                                type="text"
                                maxlength="120"
                                placeholder="BAPPERIDA Kabupaten Pringsewu"
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Subjudul / Pesan Muat</label>
                            <input
                                v-model="form.loader_subtitle"
                                type="text"
                                maxlength="180"
                                placeholder="Memuat Portal Perencanaan, Riset & Inovasi Daerah..."
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                    </div>

                    <div class="flex justify-end pt-3 border-t border-slate-100">
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                            <Save v-else class="w-4 h-4" />
                            <span>Simpan Pengaturan Loader</span>
                        </button>
                    </div>
                </form>

                <!-- PANEL LIVE PREVIEW (KANAN) -->
                <div class="lg:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                    <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                        <div class="flex items-center gap-1.5 text-[#024425]">
                            <Sparkles class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-xs font-extrabold uppercase tracking-wider">Pratinjau Langsung (Live)</h3>
                        </div>
                        <button
                            type="button"
                            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                            @click="showFullscreenDemo = true"
                        >
                            <Play class="w-3 h-3" />
                            <span>Simulasi Layar Penuh</span>
                        </button>
                    </div>

                    <SiteLoader
                        :preview="true"
                        :override-mode="form.loader_mode"
                        :override-logo="logoPreview"
                        :override-animation="form.loader_animation"
                        :override-title="form.loader_title"
                        :override-subtitle="form.loader_subtitle"
                    />

                    <p class="text-[11px] text-slate-500 text-center">
                        Status saat ini:
                        <strong :class="form.loader_enabled ? 'text-[#006c3a]' : 'text-rose-600'">
                            {{ form.loader_enabled ? 'AKTIF di Portal Publik' : 'NONAKTIF' }}
                        </strong>
                    </p>
                </div>
            </div>
        </div>

        <!-- Simulasi Layar Penuh -->
        <Teleport to="body">
            <div v-if="showFullscreenDemo" class="fixed inset-0 z-[10000] flex flex-col">
                <SiteLoader
                    :preview="true"
                    class="!flex-1 !rounded-none !border-0"
                    :override-mode="form.loader_mode"
                    :override-logo="logoPreview"
                    :override-animation="form.loader_animation"
                    :override-title="form.loader_title"
                    :override-subtitle="form.loader_subtitle"
                />
                <button
                    type="button"
                    class="fixed top-5 right-5 z-[10002] inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-lg cursor-pointer"
                    @click="showFullscreenDemo = false"
                >
                    <X class="w-4 h-4" />
                    <span>Tutup Simulasi</span>
                </button>
            </div>
        </Teleport>
    </AdminLayout>
</template>

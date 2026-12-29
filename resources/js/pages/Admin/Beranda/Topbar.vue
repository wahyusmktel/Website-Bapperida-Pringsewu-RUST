<script setup lang="ts">
import { computed } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Calendar,
    Globe,
    Save,
    RotateCcw,
    Loader2,
    Phone,
    Mail,
    Palette,
    Eye,
    Share2,
} from 'lucide-vue-next';

interface SiteSettingProp {
    id: string;
    show_topbar: boolean;
    show_datetime: boolean;
    show_language_switcher: boolean;
    topbar_bg_color: string;
    tiktok_url: string | null;
    show_tiktok: boolean;
    instagram_url: string | null;
    show_instagram: boolean;
    facebook_url: string | null;
    show_facebook: boolean;
    youtube_url: string | null;
    show_youtube: boolean;
    office_phone: string | null;
    office_email: string | null;
}

interface Props {
    settings: SiteSettingProp;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Topbar & Sosial Media' },
];

const form = useForm({
    show_topbar: props.settings.show_topbar ?? true,
    show_datetime: props.settings.show_datetime ?? true,
    show_language_switcher: props.settings.show_language_switcher ?? true,
    topbar_bg_color: props.settings.topbar_bg_color || '#024425',
    tiktok_url: props.settings.tiktok_url ?? '',
    show_tiktok: props.settings.show_tiktok ?? true,
    instagram_url: props.settings.instagram_url ?? '',
    show_instagram: props.settings.show_instagram ?? true,
    facebook_url: props.settings.facebook_url ?? '',
    show_facebook: props.settings.show_facebook ?? true,
    youtube_url: props.settings.youtube_url ?? '',
    show_youtube: props.settings.show_youtube ?? true,
    office_phone: props.settings.office_phone ?? '',
    office_email: props.settings.office_email ?? '',
});

const previewSocials = computed(() => {
    const list: { key: string; name: string; url: string }[] = [];
    if (form.show_tiktok && form.tiktok_url.trim()) {
        list.push({ key: 'tiktok', name: 'TikTok', url: form.tiktok_url.trim() });
    }
    if (form.show_instagram && form.instagram_url.trim()) {
        list.push({ key: 'instagram', name: 'Instagram', url: form.instagram_url.trim() });
    }
    if (form.show_facebook && form.facebook_url.trim()) {
        list.push({ key: 'facebook', name: 'Facebook', url: form.facebook_url.trim() });
    }
    if (form.show_youtube && form.youtube_url.trim()) {
        list.push({ key: 'youtube', name: 'YouTube', url: form.youtube_url.trim() });
    }
    return list;
});

const colorPresets = [
    { name: 'Deep Forest (Resmi)', hex: '#024425' },
    { name: 'Pringsewu Emerald', hex: '#006c3a' },
    { name: 'Emerald Gelap', hex: '#064e3b' },
    { name: 'Slate Pemerintahan', hex: '#0f172a' },
];

const submit = () => {
    if (form.processing) return;

    form.put('/admin/beranda/topbar', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Berhasil Disimpan',
                'Pengaturan Topbar & Sosial Media telah diperbarui di halaman publik.'
            );
        },
        onError: (errors) => {
            const msg = Object.values(errors)[0] || 'Periksa kembali input Anda.';
            notify.error('Gagal Menyimpan', msg);
        },
    });
};

const resetDefaults = async () => {
    const ok = await confirmAction({
        title: 'Kembalikan ke Standar Resmi?',
        text: 'Warna topbar akan dikembalikan ke #024425 dan seluruh kanal sosial media akan diaktifkan dengan nilai bawaan BAPPERIDA.',
        confirmButtonText: 'Ya, Kembalikan',
        cancelButtonText: 'Batal',
    });

    if (!ok) return;

    form.show_topbar = true;
    form.show_datetime = true;
    form.show_language_switcher = true;
    form.topbar_bg_color = '#024425';
    form.tiktok_url = 'https://www.tiktok.com/@bapperidapsw';
    form.show_tiktok = true;
    form.instagram_url = 'https://www.instagram.com/bapperidapsw';
    form.show_instagram = true;
    form.facebook_url = 'https://www.facebook.com/';
    form.show_facebook = true;
    form.youtube_url = 'https://www.youtube.com/@swarabapperida';
    form.show_youtube = true;
    form.office_phone = '0729 - 7081363';
    form.office_email = 'bapperida@pringsewukab.go.id';

    notify.info('Nilai Standar Dipulihkan', 'Klik "Simpan Perubahan" untuk menerapkan ke database.');
};
</script>

<template>
    <Head title="Topbar & Sosial Media - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Topbar & Sosial Media" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengaturan Topbar & Sosial Media
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Atur tampilan bar paling atas website, warna latar, fitur bahasa, serta tautan resmi media sosial.
                    </p>
                </div>

                <button
                    type="button"
                    class="inline-flex items-center gap-2 px-3.5 py-2 rounded-md text-xs font-semibold text-slate-700 bg-white hover:bg-slate-100 border border-slate-300 transition-colors cursor-pointer self-start sm:self-auto"
                    @click="resetDefaults"
                >
                    <RotateCcw class="w-3.5 h-3.5" />
                    <span>Standar Resmi</span>
                </button>
            </div>

            <!-- LIVE PREVIEW CARD -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3 border-b border-slate-100 flex items-center justify-between">
                    <span class="inline-flex items-center gap-2 text-xs font-bold text-[#024425]">
                        <Eye class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Pratinjau Langsung (Live Preview)</span>
                    </span>
                    <span class="text-[11px] text-slate-400">
                        {{ form.show_topbar ? 'Topbar Aktif' : 'Topbar Disembunyikan' }}
                    </span>
                </div>

                <div class="p-4 bg-slate-100/70">
                    <div
                        v-if="form.show_topbar"
                        class="rounded-sm text-emerald-50 text-xs py-2.5 px-4 sm:px-6 transition-colors duration-200"
                        :style="{ backgroundColor: form.topbar_bg_color }"
                    >
                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <!-- Left Preview -->
                            <div v-if="form.show_datetime" class="flex items-center gap-2 text-white">
                                <span class="inline-flex items-center justify-center w-6 h-6 rounded-sm bg-white/10 border border-white/15 text-emerald-300">
                                    <Calendar class="w-3.5 h-3.5" />
                                </span>
                                <span class="tabular-nums font-semibold text-xs">
                                    25 Desember 2026 | 09.15.00 WIB
                                </span>
                            </div>
                            <div v-else class="text-[11px] text-white/50 italic">
                                Tanggal & waktu disembunyikan
                            </div>

                            <!-- Right Preview -->
                            <div class="flex items-center gap-3">
                                <div v-if="previewSocials.length > 0" class="flex items-center gap-1.5">
                                    <span
                                        v-for="s in previewSocials"
                                        :key="s.key"
                                        :title="`${s.name}: ${s.url}`"
                                        class="inline-flex items-center justify-center w-7 h-7 rounded-sm bg-white/10 text-emerald-100 border border-white/15"
                                    >
                                        <svg v-if="s.key === 'tiktok'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor">
                                            <path d="M19.59 6.69a4.83 4.83 0 0 1-3.77-4.25V2h-3.45v13.67a2.89 2.89 0 0 1-5.2 1.74 2.89 2.89 0 0 1 2.31-4.64 2.93 2.93 0 0 1 .88.13V9.4a6.84 6.84 0 0 0-1-.05A6.33 6.33 0 0 0 5 20.1a6.34 6.34 0 0 0 10.86-4.43v-7a8.16 8.16 0 0 0 4.77 1.52v-3.4a4.85 4.85 0 0 1-1-.1z"/>
                                        </svg>
                                        <svg v-else-if="s.key === 'instagram'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                            <rect width="20" height="20" x="2" y="2" rx="5" ry="5"/>
                                            <path d="M16 11.37A4 4 0 1 1 12.63 8 4 4 0 0 1 16 11.37z"/>
                                            <line x1="17.5" x2="17.51" y1="6.5" y2="6.5"/>
                                        </svg>
                                        <svg v-else-if="s.key === 'facebook'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor">
                                            <path d="M22 12c0-5.523-4.477-10-10-10S2 6.477 2 12c0 4.991 3.657 9.128 8.438 9.878v-6.987h-2.54V12h2.54V9.797c0-2.506 1.492-3.89 3.777-3.89 1.094 0 2.238.195 2.238.195v2.46h-1.26c-1.243 0-1.63.771-1.63 1.562V12h2.773l-.443 2.89h-2.33v6.988C18.343 21.128 22 16.991 22 12z"/>
                                        </svg>
                                        <svg v-else-if="s.key === 'youtube'" class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor">
                                            <path d="M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814zM9.545 15.568V8.432L15.818 12l-6.273 3.568z"/>
                                        </svg>
                                    </span>
                                </div>

                                <span v-if="previewSocials.length > 0 && form.show_language_switcher" class="text-white/25">|</span>

                                <div
                                    v-if="form.show_language_switcher"
                                    class="inline-flex items-center p-0.5 rounded-sm bg-black/20 border border-white/15"
                                >
                                    <Globe class="w-3 h-3 text-emerald-300 mx-1.5" />
                                    <span class="px-2 py-1 rounded-[3px] text-[10px] font-extrabold bg-emerald-400 text-[#024425] leading-none">
                                        ID
                                    </span>
                                    <span class="px-2 py-1 rounded-[3px] text-[10px] font-semibold text-emerald-100 leading-none">
                                        EN
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div
                        v-else
                        class="rounded-sm border border-dashed border-slate-300 py-4 text-center text-xs text-slate-500 bg-white"
                    >
                        Topbar dinonaktifkan dan tidak akan tampil pada halaman publik.
                    </div>
                </div>
            </section>

            <!-- MAIN FORM -->
            <form @submit.prevent="submit" class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                <!-- Left Column: Visual & Contact -->
                <div class="lg:col-span-5 space-y-6">
                    <!-- Tampilan Topbar -->
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                        <div class="flex items-center gap-2 pb-3 border-b border-slate-100">
                            <Palette class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-sm font-bold text-[#024425]">
                                Tampilan & Visibilitas Topbar
                            </h3>
                        </div>

                        <div class="space-y-3">
                            <label class="flex items-center justify-between gap-3 p-3 rounded-md border border-slate-200 hover:bg-slate-50 cursor-pointer">
                                <div>
                                    <span class="block text-xs font-bold text-slate-800">Tampilkan Topbar</span>
                                    <span class="block text-[11px] text-slate-500">Aktifkan bar paling atas portal publik</span>
                                </div>
                                <input
                                    v-model="form.show_topbar"
                                    type="checkbox"
                                    class="w-4 h-4 accent-[#024425] cursor-pointer"
                                />
                            </label>

                            <label class="flex items-center justify-between gap-3 p-3 rounded-md border border-slate-200 hover:bg-slate-50 cursor-pointer">
                                <div>
                                    <span class="block text-xs font-bold text-slate-800">Tanggal & Jam WIB Real-Time</span>
                                    <span class="block text-[11px] text-slate-500">Tampilkan kalender & waktu WIB di sisi kiri</span>
                                </div>
                                <input
                                    v-model="form.show_datetime"
                                    type="checkbox"
                                    class="w-4 h-4 accent-[#024425] cursor-pointer"
                                />
                            </label>

                            <label class="flex items-center justify-between gap-3 p-3 rounded-md border border-slate-200 hover:bg-slate-50 cursor-pointer">
                                <div>
                                    <span class="block text-xs font-bold text-slate-800">Language Switcher (ID / EN)</span>
                                    <span class="block text-[11px] text-slate-500">Tombol alih bahasa otomatis seluruh situs</span>
                                </div>
                                <input
                                    v-model="form.show_language_switcher"
                                    type="checkbox"
                                    class="w-4 h-4 accent-[#024425] cursor-pointer"
                                />
                            </label>
                        </div>

                        <!-- Color Picker -->
                        <div class="space-y-2 pt-2">
                            <label for="topbar_bg_color" class="block text-xs font-bold text-slate-700">
                                Warna Background Topbar
                            </label>
                            <div class="flex items-center gap-2.5">
                                <input
                                    v-model="form.topbar_bg_color"
                                    type="color"
                                    aria-label="Pilih warna background topbar"
                                    class="w-11 h-10 rounded-md border border-slate-300 p-1 bg-white cursor-pointer"
                                />
                                <input
                                    id="topbar_bg_color"
                                    v-model="form.topbar_bg_color"
                                    type="text"
                                    maxlength="7"
                                    placeholder="#024425"
                                    class="flex-1 px-3 py-2 rounded-md border border-slate-300 text-xs font-mono font-bold text-slate-800 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                            </div>
                            <div class="flex flex-wrap gap-1.5 pt-1">
                                <button
                                    v-for="preset in colorPresets"
                                    :key="preset.hex"
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-2 py-1 rounded-sm border border-slate-200 hover:border-slate-400 text-[10px] font-semibold text-slate-700 bg-slate-50 cursor-pointer"
                                    @click="form.topbar_bg_color = preset.hex"
                                >
                                    <span class="w-3 h-3 rounded-xs border border-black/15" :style="{ backgroundColor: preset.hex }" />
                                    <span>{{ preset.name }}</span>
                                </button>
                            </div>
                            <p v-if="form.errors.topbar_bg_color" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.topbar_bg_color }}
                            </p>
                        </div>
                    </div>

                    <!-- Kontak Ringkas -->
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                        <div class="flex items-center gap-2 pb-3 border-b border-slate-100">
                            <Phone class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-sm font-bold text-[#024425]">
                                Kontak Resmi Instansi
                            </h3>
                        </div>

                        <div class="space-y-3">
                            <div>
                                <label for="office_phone" class="block text-xs font-bold text-slate-700 mb-1">
                                    Nomor Telepon Kantor
                                </label>
                                <div class="relative">
                                    <Phone class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                                    <input
                                        id="office_phone"
                                        v-model="form.office_phone"
                                        type="text"
                                        placeholder="0729 - 7081363"
                                        class="w-full pl-9 pr-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                    />
                                </div>
                            </div>

                            <div>
                                <label for="office_email" class="block text-xs font-bold text-slate-700 mb-1">
                                    Email Resmi BAPPERIDA
                                </label>
                                <div class="relative">
                                    <Mail class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                                    <input
                                        id="office_email"
                                        v-model="form.office_email"
                                        type="email"
                                        placeholder="bapperida@pringsewukab.go.id"
                                        class="w-full pl-9 pr-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                    />
                                </div>
                                <p v-if="form.errors.office_email" class="text-xs text-rose-600 mt-1 font-medium">
                                    {{ form.errors.office_email }}
                                </p>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Right Column: Social Media Channels -->
                <div class="lg:col-span-7 space-y-6">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-5">
                        <div class="flex items-center justify-between pb-3 border-b border-slate-100">
                            <div class="flex items-center gap-2">
                                <Share2 class="w-4 h-4 text-[#006c3a]" />
                                <h3 class="text-sm font-bold text-[#024425]">
                                    Kanal Sosial Media Resmi
                                </h3>
                            </div>
                            <span class="text-[11px] text-slate-400">
                                Wajib diawali https://
                            </span>
                        </div>

                        <!-- TikTok -->
                        <div class="p-4 rounded-md border border-slate-200 space-y-2.5">
                            <div class="flex items-center justify-between">
                                <label for="tiktok_url" class="text-xs font-bold text-slate-800">
                                    TikTok
                                </label>
                                <label class="inline-flex items-center gap-2 text-xs font-semibold text-slate-600 cursor-pointer">
                                    <input v-model="form.show_tiktok" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span>Tampilkan</span>
                                </label>
                            </div>
                            <input
                                id="tiktok_url"
                                v-model="form.tiktok_url"
                                type="url"
                                placeholder="https://www.tiktok.com/@bapperidapsw"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                            <p v-if="form.errors.tiktok_url" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.tiktok_url }}
                            </p>
                        </div>

                        <!-- Instagram -->
                        <div class="p-4 rounded-md border border-slate-200 space-y-2.5">
                            <div class="flex items-center justify-between">
                                <label for="instagram_url" class="text-xs font-bold text-slate-800">
                                    Instagram
                                </label>
                                <label class="inline-flex items-center gap-2 text-xs font-semibold text-slate-600 cursor-pointer">
                                    <input v-model="form.show_instagram" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span>Tampilkan</span>
                                </label>
                            </div>
                            <input
                                id="instagram_url"
                                v-model="form.instagram_url"
                                type="url"
                                placeholder="https://www.instagram.com/bapperidapsw"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                            <p v-if="form.errors.instagram_url" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.instagram_url }}
                            </p>
                        </div>

                        <!-- Facebook -->
                        <div class="p-4 rounded-md border border-slate-200 space-y-2.5">
                            <div class="flex items-center justify-between">
                                <label for="facebook_url" class="text-xs font-bold text-slate-800">
                                    Facebook
                                </label>
                                <label class="inline-flex items-center gap-2 text-xs font-semibold text-slate-600 cursor-pointer">
                                    <input v-model="form.show_facebook" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span>Tampilkan</span>
                                </label>
                            </div>
                            <input
                                id="facebook_url"
                                v-model="form.facebook_url"
                                type="url"
                                placeholder="https://www.facebook.com/bapperidapringsewu"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                            <p v-if="form.errors.facebook_url" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.facebook_url }}
                            </p>
                        </div>

                        <!-- YouTube -->
                        <div class="p-4 rounded-md border border-slate-200 space-y-2.5">
                            <div class="flex items-center justify-between">
                                <label for="youtube_url" class="text-xs font-bold text-slate-800">
                                    YouTube
                                </label>
                                <label class="inline-flex items-center gap-2 text-xs font-semibold text-slate-600 cursor-pointer">
                                    <input v-model="form.show_youtube" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span>Tampilkan</span>
                                </label>
                            </div>
                            <input
                                id="youtube_url"
                                v-model="form.youtube_url"
                                type="url"
                                placeholder="https://www.youtube.com/@swarabapperida"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                            />
                            <p v-if="form.errors.youtube_url" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.youtube_url }}
                            </p>
                        </div>

                        <!-- Submit Bar -->
                        <div class="pt-2 flex items-center justify-end gap-3 border-t border-slate-100">
                            <button
                                type="submit"
                                :disabled="form.processing"
                                class="nav-gloss inline-flex items-center justify-center gap-2 px-6 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] disabled:opacity-65 disabled:cursor-not-allowed transition-all shadow-xs cursor-pointer"
                            >
                                <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                                <Save v-else class="w-4 h-4" />
                                <span>{{ form.processing ? 'Menyimpan Perubahan...' : 'Simpan Perubahan' }}</span>
                            </button>
                        </div>
                    </div>
                </div>
            </form>
        </div>
    </AdminLayout>
</template>

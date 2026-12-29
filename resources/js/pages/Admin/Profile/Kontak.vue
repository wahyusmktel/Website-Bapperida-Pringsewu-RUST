<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    PhoneCall,
    Save,
    Loader2,
    ExternalLink,
    MapPin,
} from 'lucide-vue-next';

interface ContactSettingData {
    id: string;
    hero_title: string;
    hero_subtitle: string;
    office_address: string;
    office_hours: string;
    office_phone: string;
    call_center: string;
    office_email: string;
    website_url: string;
    instagram_handle: string;
    instagram_url: string;
    instagram_desc: string;
    youtube_handle: string;
    youtube_url: string;
    youtube_desc: string;
    maps_embed_url: string;
    maps_direct_url: string;
    lapor_url: string;
}

interface SocialSyncData {
    show_instagram: boolean;
    show_youtube: boolean;
    facebook_url: string;
    show_facebook: boolean;
    tiktok_url: string;
    show_tiktok: boolean;
}

interface Props {
    contact: ContactSettingData;
    social_sync?: SocialSyncData;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Kontak & Sosial Media' },
];

const form = useForm({
    hero_title: props.contact.hero_title,
    hero_subtitle: props.contact.hero_subtitle,
    office_address: props.contact.office_address,
    office_hours: props.contact.office_hours,
    office_phone: props.contact.office_phone,
    call_center: props.contact.call_center,
    office_email: props.contact.office_email,
    website_url: props.contact.website_url,
    instagram_handle: props.contact.instagram_handle,
    instagram_url: props.contact.instagram_url,
    instagram_desc: props.contact.instagram_desc,
    youtube_handle: props.contact.youtube_handle,
    youtube_url: props.contact.youtube_url,
    youtube_desc: props.contact.youtube_desc,
    maps_embed_url: props.contact.maps_embed_url,
    maps_direct_url: props.contact.maps_direct_url,
    lapor_url: props.contact.lapor_url,
    show_instagram: props.social_sync?.show_instagram ?? true,
    show_youtube: props.social_sync?.show_youtube ?? true,
    facebook_url: props.social_sync?.facebook_url || 'https://www.facebook.com/',
    show_facebook: props.social_sync?.show_facebook ?? true,
    tiktok_url: props.social_sync?.tiktok_url || 'https://www.tiktok.com/@bapperidapsw',
    show_tiktok: props.social_sync?.show_tiktok ?? true,
});

const submit = () => {
    if (form.processing) return;
    form.put('/admin/profil/kontak', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Kontak & Peta Disimpan',
                'Informasi kontak, media sosial, dan peta lokasi pada /profil/kontak telah diperbarui.'
            );
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    });
};
</script>

<template>
    <Head title="Kontak & Peta Lokasi - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Kontak & Peta Lokasi" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Pengelolaan Profil &amp; Kelembagaan
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Kontak Kami, Media Sosial &amp; Peta Lokasi
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/profil/kontak"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <PhoneCall class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Halaman Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="nav-gloss inline-flex items-center gap-2 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                        <Save v-else class="w-3.5 h-3.5" />
                        <span>Simpan Perubahan</span>
                    </button>
                </div>
            </div>

            <!-- Info Banner Sinkronisasi Global -->
            <div class="rounded-lg border border-emerald-200 bg-emerald-50/75 px-4 py-3 text-xs text-[#024425] leading-relaxed">
                <strong class="font-extrabold">Pusat Data Terpadu (Single Source of Truth):</strong>
                Seluruh perubahan <strong>Alamat Kantor, Nomor Telepon, Email, Instagram, YouTube, Facebook, dan TikTok</strong> di halaman ini otomatis tersinkron ke <strong>Topbar</strong>, <strong>Footer</strong>, dan <strong>Halaman Kontak Publik (/profil/kontak)</strong> sekaligus.
            </div>

            <!-- 1. Alamat & Kontak Kantor -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                    1. Header &amp; Informasi Kantor Pusat
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Halaman *</label>
                        <input v-model="form.hero_title" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Email Resmi *</label>
                        <input v-model="form.office_email" type="email" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Subjudul Header *</label>
                        <textarea v-model="form.hero_subtitle" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Lengkap Kantor *</label>
                        <textarea v-model="form.office_address" rows="3" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Jam Pelayanan Kantor *</label>
                        <textarea v-model="form.office_hours" rows="3" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Telepon Kantor *</label>
                        <input v-model="form.office_phone" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Call Center Pemkab</label>
                        <input v-model="form.call_center" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">URL Website Resmi</label>
                        <input v-model="form.website_url" type="url" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">URL SPAN-LAPOR!</label>
                        <input v-model="form.lapor_url" type="url" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 2. Kartu Media Sosial (Instagram, YouTube, Facebook, TikTok) -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                    2. Akun Media Sosial Resmi (Terintegrasi Topbar, Footer &amp; Halaman Kontak)
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-5">
                    <div class="p-4 rounded-sm border border-pink-200 bg-pink-50/30 space-y-3">
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-extrabold text-pink-700 uppercase">Instagram Resmi</span>
                            <label class="inline-flex items-center gap-1.5 text-[11px] font-bold text-slate-600 cursor-pointer">
                                <input v-model="form.show_instagram" type="checkbox" class="rounded accent-[#024425]" />
                                <span>Tampil di Topbar</span>
                            </label>
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">Username / Handle</label>
                            <input v-model="form.instagram_handle" type="text" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">URL Instagram</label>
                            <input v-model="form.instagram_url" type="url" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">Deskripsi Kartu</label>
                            <textarea v-model="form.instagram_desc" rows="2" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>

                    <div class="p-4 rounded-sm border border-red-200 bg-red-50/30 space-y-3">
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-extrabold text-red-700 uppercase">YouTube Channel</span>
                            <label class="inline-flex items-center gap-1.5 text-[11px] font-bold text-slate-600 cursor-pointer">
                                <input v-model="form.show_youtube" type="checkbox" class="rounded accent-[#024425]" />
                                <span>Tampil di Topbar</span>
                            </label>
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">Nama Channel</label>
                            <input v-model="form.youtube_handle" type="text" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">URL YouTube</label>
                            <input v-model="form.youtube_url" type="url" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">Deskripsi Kartu</label>
                            <textarea v-model="form.youtube_desc" rows="2" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>

                    <div class="p-4 rounded-sm border border-blue-200 bg-blue-50/30 space-y-3">
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-extrabold text-blue-700 uppercase">Facebook Resmi</span>
                            <label class="inline-flex items-center gap-1.5 text-[11px] font-bold text-slate-600 cursor-pointer">
                                <input v-model="form.show_facebook" type="checkbox" class="rounded accent-[#024425]" />
                                <span>Tampil di Topbar</span>
                            </label>
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">URL Halaman Facebook</label>
                            <input v-model="form.facebook_url" type="url" placeholder="https://www.facebook.com/..." class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>

                    <div class="p-4 rounded-sm border border-slate-300 bg-slate-50/70 space-y-3">
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-extrabold text-slate-800 uppercase">TikTok Resmi</span>
                            <label class="inline-flex items-center gap-1.5 text-[11px] font-bold text-slate-600 cursor-pointer">
                                <input v-model="form.show_tiktok" type="checkbox" class="rounded accent-[#024425]" />
                                <span>Tampil di Topbar</span>
                            </label>
                        </div>
                        <div>
                            <label class="block text-[11px] font-bold text-slate-700 mb-1">URL Akun TikTok</label>
                            <input v-model="form.tiktok_url" type="url" placeholder="https://www.tiktok.com/@bapperidapsw" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>
                </div>
            </section>

            <!-- 3. Google Maps Embed & Direct Link -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100 inline-flex items-center gap-1.5">
                    <MapPin class="w-4 h-4 text-[#006c3a]" />
                    <span>3. Peta Lokasi Google Maps</span>
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">URL Embed Google Maps (iframe src)</label>
                        <input v-model="form.maps_embed_url" type="url" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">URL Langsung Google Maps (Tombol Navigasi)</label>
                        <input v-model="form.maps_direct_url" type="url" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                </div>

                <div v-if="form.maps_embed_url" class="rounded-md overflow-hidden border border-slate-200">
                    <iframe :src="form.maps_embed_url" width="100%" height="260" style="border:0;" loading="lazy" title="Pratinjau Peta Lokasi" />
                </div>

                <div class="flex justify-end pt-3 border-t border-slate-100">
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                        <Save v-else class="w-4 h-4" />
                        <span>Simpan Pengaturan Kontak</span>
                    </button>
                </div>
            </section>
        </form>
    </AdminLayout>
</template>

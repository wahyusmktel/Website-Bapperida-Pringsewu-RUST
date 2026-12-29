<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { Save, Loader2, Plus, Trash2, ExternalLink } from 'lucide-vue-next';

interface FooterLinkItem {
    label: string;
    url: string;
    is_external: boolean;
}

interface FooterConfig {
    brand_title: string;
    brand_subtitle: string;
    description: string;
    address: string;
    phone: string;
    email: string;
    instagram_label: string;
    instagram_url: string;
    youtube_label: string;
    youtube_url: string;
    copyright_text: string;
    service_links: FooterLinkItem[];
    portal_links: FooterLinkItem[];
}

interface Props {
    footer: FooterConfig;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Footer Website' },
];

const form = useForm<FooterConfig>({
    brand_title: props.footer.brand_title,
    brand_subtitle: props.footer.brand_subtitle,
    description: props.footer.description,
    address: props.footer.address,
    phone: props.footer.phone,
    email: props.footer.email,
    instagram_label: props.footer.instagram_label,
    instagram_url: props.footer.instagram_url,
    youtube_label: props.footer.youtube_label,
    youtube_url: props.footer.youtube_url,
    copyright_text: props.footer.copyright_text,
    service_links: props.footer.service_links.map((l) => ({ ...l })),
    portal_links: props.footer.portal_links.map((l) => ({ ...l })),
});

const addServiceLink = () => {
    form.service_links.push({ label: '', url: '/', is_external: false });
};

const removeServiceLink = (idx: number) => {
    if (form.service_links.length <= 1) return;
    form.service_links.splice(idx, 1);
};

const addPortalLink = () => {
    form.portal_links.push({ label: '', url: 'https://', is_external: true });
};

const removePortalLink = (idx: number) => {
    if (form.portal_links.length <= 1) return;
    form.portal_links.splice(idx, 1);
};

const submit = () => {
    if (form.processing) return;
    form.post('/admin/beranda/footer', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Tersimpan', 'Pengaturan Footer Website berhasil diperbarui di seluruh halaman.');
        },
        onError: () => {
            notify.error('Gagal Menyimpan', 'Periksa kembali isian formulir footer.');
        },
    });
};
</script>

<template>
    <Head title="Pengaturan Footer Website - Admin BAPPERIDA" />

    <AdminLayout title="Footer Website" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h1 class="text-xl font-extrabold text-slate-900">Pengaturan Footer Website</h1>
                    <p class="text-xs text-slate-500 mt-1">
                        Kelola informasi instansi, kontak resmi, tautan layanan publik, portal terintegrasi, dan hak cipta pada bagian footer seluruh portal.
                    </p>
                </div>
                <div class="flex items-center gap-2">
                    <a
                        href="/"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-slate-700 text-xs font-bold transition-colors"
                    >
                        <ExternalLink class="w-3.5 h-3.5" />
                        <span>Lihat Portal</span>
                    </a>
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] disabled:opacity-60 text-white text-xs font-bold shadow-xs transition-colors cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                        <Save v-else class="w-4 h-4" />
                        <span>{{ form.processing ? 'Menyimpan...' : 'Simpan Footer' }}</span>
                    </button>
                </div>
            </div>

            <!-- Identitas & Kontak -->
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-4">
                    <h2 class="text-sm font-extrabold text-[#024425] border-b border-slate-100 pb-2.5">
                        1. Identitas Lembaga &amp; Hak Cipta
                    </h2>
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                        <div class="space-y-1">
                            <label class="block text-xs font-bold text-slate-700">Nama Lembaga *</label>
                            <input v-model="form.brand_title" type="text" required class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="space-y-1">
                            <label class="block text-xs font-bold text-slate-700">Subjudul Wilayah *</label>
                            <input v-model="form.brand_subtitle" type="text" required class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>
                    <div class="space-y-1">
                        <label class="block text-xs font-bold text-slate-700">Deskripsi Singkat *</label>
                        <textarea v-model="form.description" rows="4" required class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="space-y-1">
                        <label class="block text-xs font-bold text-slate-700">Teks Hak Cipta (Copyright)</label>
                        <input v-model="form.copyright_text" type="text" class="w-full px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>

                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 flex flex-col justify-between space-y-4">
                    <div class="space-y-4">
                        <h2 class="text-sm font-extrabold text-[#024425] border-b border-slate-100 pb-2.5">
                            2. Kontak, Lokasi &amp; Media Sosial (Terintegrasi Otomatis)
                        </h2>
                        <div class="rounded-lg border border-emerald-200 bg-emerald-50/70 p-3.5 text-xs text-[#024425] leading-relaxed">
                            Alamat kantor, nomor telepon, email, Instagram, YouTube, Facebook, dan TikTok kini dikelola terpusat pada satu halaman <strong>Kontak &amp; Sosial Media</strong> agar otomatis tersinkron ke Topbar, Footer, dan Halaman Kontak.
                        </div>
                        <dl class="space-y-2 text-xs">
                            <div class="flex justify-between gap-3 py-1.5 border-b border-slate-100">
                                <dt class="text-slate-500 font-semibold shrink-0">Alamat</dt>
                                <dd class="text-slate-800 text-right">{{ form.address }}</dd>
                            </div>
                            <div class="flex justify-between gap-3 py-1.5 border-b border-slate-100">
                                <dt class="text-slate-500 font-semibold shrink-0">Telepon</dt>
                                <dd class="text-slate-800 font-medium">{{ form.phone }}</dd>
                            </div>
                            <div class="flex justify-between gap-3 py-1.5 border-b border-slate-100">
                                <dt class="text-slate-500 font-semibold shrink-0">Email</dt>
                                <dd class="text-slate-800 font-medium">{{ form.email }}</dd>
                            </div>
                            <div class="flex justify-between gap-3 py-1.5 border-b border-slate-100">
                                <dt class="text-slate-500 font-semibold shrink-0">Instagram</dt>
                                <dd class="text-slate-800 font-medium">{{ form.instagram_label }}</dd>
                            </div>
                            <div class="flex justify-between gap-3 py-1.5">
                                <dt class="text-slate-500 font-semibold shrink-0">YouTube</dt>
                                <dd class="text-slate-800 font-medium">{{ form.youtube_label }}</dd>
                            </div>
                        </dl>
                    </div>
                    <div class="pt-2">
                        <Link
                            href="/admin/profil/kontak"
                            class="inline-flex items-center justify-center gap-2 w-full px-4 py-2.5 rounded-lg bg-emerald-50 hover:bg-emerald-100 border border-emerald-200 text-[#024425] text-xs font-bold transition-colors"
                        >
                            <span>Ubah Alamat, Kontak &amp; Sosial Media di Pusat Data</span>
                            <ExternalLink class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </div>
            </div>

            <!-- Tautan Layanan Publik & Portal Terintegrasi -->
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-4">
                    <div class="flex items-center justify-between border-b border-slate-100 pb-2.5">
                        <h2 class="text-sm font-extrabold text-[#024425]">3. Tautan Layanan Publik</h2>
                        <button
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-bold text-[#006c3a] hover:text-[#024425] cursor-pointer"
                            @click="addServiceLink"
                        >
                            <Plus class="w-3.5 h-3.5" />
                            <span>Tambah Tautan</span>
                        </button>
                    </div>
                    <div class="space-y-3">
                        <div
                            v-for="(item, idx) in form.service_links"
                            :key="`s-${idx}`"
                            class="p-3 rounded-lg bg-slate-50 border border-slate-200/80 space-y-2"
                        >
                            <div class="flex items-center gap-2">
                                <input v-model="item.label" type="text" placeholder="Label tautan..." class="flex-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                                <button
                                    type="button"
                                    :disabled="form.service_links.length <= 1"
                                    class="p-1.5 rounded-md text-rose-600 hover:bg-rose-50 disabled:opacity-35 cursor-pointer"
                                    @click="removeServiceLink(idx)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                            <div class="flex items-center gap-3">
                                <input v-model="item.url" type="text" placeholder="/layanan atau https://..." class="flex-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white text-xs font-mono outline-none focus:border-[#006c3a]" />
                                <label class="inline-flex items-center gap-1.5 text-[11px] font-semibold text-slate-600 shrink-0 cursor-pointer">
                                    <input v-model="item.is_external" type="checkbox" class="rounded accent-[#024425]" />
                                    <span>Tab Baru</span>
                                </label>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-4">
                    <div class="flex items-center justify-between border-b border-slate-100 pb-2.5">
                        <h2 class="text-sm font-extrabold text-[#024425]">4. Portal Terintegrasi</h2>
                        <button
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-bold text-[#006c3a] hover:text-[#024425] cursor-pointer"
                            @click="addPortalLink"
                        >
                            <Plus class="w-3.5 h-3.5" />
                            <span>Tambah Portal</span>
                        </button>
                    </div>
                    <div class="space-y-3">
                        <div
                            v-for="(item, idx) in form.portal_links"
                            :key="`p-${idx}`"
                            class="p-3 rounded-lg bg-slate-50 border border-slate-200/80 space-y-2"
                        >
                            <div class="flex items-center gap-2">
                                <input v-model="item.label" type="text" placeholder="Nama portal..." class="flex-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                                <button
                                    type="button"
                                    :disabled="form.portal_links.length <= 1"
                                    class="p-1.5 rounded-md text-rose-600 hover:bg-rose-50 disabled:opacity-35 cursor-pointer"
                                    @click="removePortalLink(idx)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                            <div class="flex items-center gap-3">
                                <input v-model="item.url" type="text" placeholder="https://..." class="flex-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white text-xs font-mono outline-none focus:border-[#006c3a]" />
                                <label class="inline-flex items-center gap-1.5 text-[11px] font-semibold text-slate-600 shrink-0 cursor-pointer">
                                    <input v-model="item.is_external" type="checkbox" class="rounded accent-[#024425]" />
                                    <span>Tab Baru</span>
                                </label>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </form>
    </AdminLayout>
</template>

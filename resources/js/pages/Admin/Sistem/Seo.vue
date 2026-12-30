<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    Search,
    Globe,
    Share2,
    Save,
    Loader2,
    Upload,
    ExternalLink,
    CheckCircle2,
    AlertTriangle,
    FileCode2,
    Building2,
} from 'lucide-vue-next';

interface SeoConfigData {
    site_title: string;
    title_separator: string;
    meta_description: string;
    meta_keywords: string;
    canonical_base_url: string;
    robots_policy: string;
    og_site_name: string;
    og_title: string;
    og_description: string;
    og_image_path: string;
    twitter_card: string;
    twitter_handle: string;
    google_site_verification: string;
    bing_site_verification: string;
    organization_name: string;
    organization_alt_name: string;
    organization_address: string;
    sitemap_enabled: boolean;
}

interface Props {
    seoConfig: SeoConfigData;
    seoStats: {
        static_pages: number;
        published_news: number;
        public_documents: number;
        total_sitemap_urls: number;
    };
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Sistem & Keamanan' },
    { label: 'Pengaturan SEO' },
];

const ogPreview = ref<string>(props.seoConfig.og_image_path || '/images/hero/hero_welcome_arch.jpg');
const ogInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    site_title: props.seoConfig.site_title,
    title_separator: props.seoConfig.title_separator,
    meta_description: props.seoConfig.meta_description,
    meta_keywords: props.seoConfig.meta_keywords,
    canonical_base_url: props.seoConfig.canonical_base_url,
    robots_policy: props.seoConfig.robots_policy,
    og_site_name: props.seoConfig.og_site_name,
    og_title: props.seoConfig.og_title,
    og_description: props.seoConfig.og_description,
    og_image_path: props.seoConfig.og_image_path,
    twitter_card: props.seoConfig.twitter_card,
    twitter_handle: props.seoConfig.twitter_handle,
    google_site_verification: props.seoConfig.google_site_verification,
    bing_site_verification: props.seoConfig.bing_site_verification,
    organization_name: props.seoConfig.organization_name,
    organization_alt_name: props.seoConfig.organization_alt_name,
    organization_address: props.seoConfig.organization_address,
    sitemap_enabled: props.seoConfig.sitemap_enabled,
    og_image_file: null as File | null,
});

const onSelectOgImage = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.og_image_file = file;
    ogPreview.value = URL.createObjectURL(file);
};

const seoChecklist = computed(() => [
    {
        label: 'Panjang Meta Title ideal (30–90 karakter)',
        ok: form.site_title.length >= 30 && form.site_title.length <= 120,
    },
    {
        label: 'Panjang Meta Description optimal (100–220 karakter)',
        ok: form.meta_description.length >= 100 && form.meta_description.length <= 260,
    },
    {
        label: 'Canonical Base URL menggunakan HTTPS resmi',
        ok: form.canonical_base_url.startsWith('https://'),
    },
    {
        label: 'Gambar Open Graph (WhatsApp / Sosmed) tersedia',
        ok: Boolean(ogPreview.value),
    },
    {
        label: 'Sitemap XML dinamis (/sitemap.xml) aktif',
        ok: form.sitemap_enabled,
    },
]);

const submit = () => {
    if (form.processing) return;
    form.post('/admin/seo', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Pengaturan SEO Tersimpan', 'Meta tag, Open Graph, JSON-LD, dan Sitemap langsung aktif di portal.');
            form.og_image_file = null;
            if (ogInputRef.value) ogInputRef.value.value = '';
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir SEO.');
        },
    });
};
</script>

<template>
    <Head title="Pengaturan SEO - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Pengaturan SEO" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Optimasi Mesin Pencari (Google, Bing, Open Graph &amp; JSON-LD)
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengaturan SEO &amp; Indeksasi Portal Publik
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/sitemap.xml"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <FileCode2 class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Buka /sitemap.xml</span>
                        <ExternalLink class="w-3 h-3" />
                    </a>
                    <a
                        href="/robots.txt"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700"
                    >
                        <span>Buka /robots.txt</span>
                        <ExternalLink class="w-3 h-3" />
                    </a>
                </div>
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Kolom Kiri: Formulir Pengaturan SEO -->
                <form @submit.prevent="submit" class="lg:col-span-7 space-y-5">
                    <!-- 1. Meta Tag Dasar -->
                    <section class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs space-y-4">
                        <div class="flex items-center gap-2 pb-2.5 border-b border-slate-100">
                            <Search class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                1. Identitas &amp; Meta Tag Utama
                            </h3>
                        </div>

                        <div>
                            <div class="flex items-center justify-between mb-1">
                                <label class="text-xs font-bold text-slate-700">Judul Situs Default (Meta Title) *</label>
                                <span class="text-[10px] font-mono text-slate-400">{{ form.site_title.length }} / 180</span>
                            </div>
                            <input
                                v-model="form.site_title"
                                type="text"
                                required
                                maxlength="180"
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div>
                            <div class="flex items-center justify-between mb-1">
                                <label class="text-xs font-bold text-slate-700">Deskripsi Situs (Meta Description) *</label>
                                <span class="text-[10px] font-mono text-slate-400">{{ form.meta_description.length }} / 350</span>
                            </div>
                            <textarea
                                v-model="form.meta_description"
                                rows="3"
                                required
                                maxlength="350"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kata Kunci Utama (Meta Keywords)</label>
                            <textarea
                                v-model="form.meta_keywords"
                                rows="2"
                                maxlength="500"
                                placeholder="Pisahkan dengan koma..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Canonical Base URL *</label>
                                <input
                                    v-model="form.canonical_base_url"
                                    type="url"
                                    required
                                    placeholder="https://bapperida.pringsewukab.go.id"
                                    class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]"
                                />
                            </div>
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Kebijakan Robots Meta</label>
                                <select
                                    v-model="form.robots_policy"
                                    class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                                >
                                    <option value="index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1">
                                        Index &amp; Follow (Rekomendasi Google)
                                    </option>
                                    <option value="index, follow">Index &amp; Follow Standar</option>
                                    <option value="noindex, nofollow">NoIndex (Mode Pemeliharaan)</option>
                                </select>
                            </div>
                        </div>
                    </section>

                    <!-- 2. Open Graph & Twitter Card -->
                    <section class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs space-y-4">
                        <div class="flex items-center gap-2 pb-2.5 border-b border-slate-100">
                            <Share2 class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                2. Open Graph &amp; Pratinjau Bagikan (WhatsApp / Media Sosial)
                            </h3>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">OG Site Name</label>
                                <input v-model="form.og_site_name" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Handle Twitter / X</label>
                                <input v-model="form.twitter_handle" type="text" placeholder="@bapperidapsw" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Open Graph (og:title)</label>
                            <input v-model="form.og_title" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi Open Graph (og:description)</label>
                            <textarea v-model="form.og_description" rows="2" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="p-3.5 rounded-sm bg-slate-50 border border-slate-200 flex flex-col sm:flex-row sm:items-center gap-4">
                            <img :src="ogPreview" alt="OG Preview" class="w-32 h-20 rounded-xs object-cover border border-slate-300 shrink-0" />
                            <div class="space-y-1.5">
                                <span class="block text-xs font-bold text-slate-800">Gambar Default Share (1200x630 px, Maks 4 MB)</span>
                                <label
                                    for="seo_og_upload"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors"
                                >
                                    <Upload class="w-3.5 h-3.5" />
                                    <span>Unggah Gambar OG Baru</span>
                                </label>
                                <input id="seo_og_upload" ref="ogInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectOgImage" />
                            </div>
                        </div>
                    </section>

                    <!-- 3. Verifikasi & JSON-LD GovernmentOrganization -->
                    <section class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs space-y-4">
                        <div class="flex items-center gap-2 pb-2.5 border-b border-slate-100">
                            <Building2 class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                3. Verifikasi Webmaster &amp; Schema JSON-LD Instansi
                            </h3>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Google Search Console Verification</label>
                                <input v-model="form.google_site_verification" type="text" placeholder="Kode meta content verifikasi Google..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                            </div>
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Bing Webmaster Verification</label>
                                <input v-model="form.bing_site_verification" type="text" placeholder="Kode meta msvalidate.01..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                            </div>
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Nama Instansi (JSON-LD)</label>
                                <input v-model="form.organization_name" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                            </div>
                            <div>
                                <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap Resmi (alternateName)</label>
                                <input v-model="form.organization_alt_name" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Kantor (PostalAddress JSON-LD)</label>
                            <input v-model="form.organization_address" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <label class="flex items-center gap-2.5 pt-1 cursor-pointer">
                            <input v-model="form.sitemap_enabled" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span class="text-xs font-bold text-slate-800">Aktifkan Sitemap XML Otomatis (`/sitemap.xml`) untuk seluruh halaman &amp; berita</span>
                        </label>

                        <div class="flex justify-end pt-3 border-t border-slate-100">
                            <button
                                type="submit"
                                :disabled="form.processing"
                                class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                                <Save v-else class="w-4 h-4" />
                                <span>Simpan Pengaturan SEO</span>
                            </button>
                        </div>
                    </section>
                </form>

                <!-- Kolom Kanan: Live Preview Google SERP, Sosmed & Status Sitemap -->
                <div class="lg:col-span-5 space-y-5">
                    <!-- Google Search Preview -->
                    <section class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs space-y-3">
                        <div class="flex items-center gap-2 pb-2 border-b border-slate-100">
                            <Globe class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Pratinjau Hasil Pencarian Google (SERP)
                            </h3>
                        </div>
                        <div class="p-4 rounded-sm bg-slate-50 border border-slate-200/80 space-y-1">
                            <div class="flex items-center gap-2">
                                <img src="/images/logo_pringsewu.png" alt="Favicon" class="w-4 h-4 object-contain" />
                                <span class="text-[11px] text-slate-600 truncate">{{ form.canonical_base_url }}</span>
                            </div>
                            <div class="text-sm font-bold text-[#1a0dab] leading-snug line-clamp-2">
                                {{ form.site_title || 'BAPPERIDA Kabupaten Pringsewu' }}
                            </div>
                            <p class="text-xs text-slate-600 leading-relaxed line-clamp-3">
                                {{ form.meta_description }}
                            </p>
                        </div>
                    </section>

                    <!-- Open Graph Card Preview -->
                    <section class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs space-y-3">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                            Pratinjau Share WhatsApp / Facebook
                        </h3>
                        <div class="rounded-sm border border-slate-200 overflow-hidden bg-slate-50">
                            <img :src="ogPreview" alt="OG Share Preview" class="w-full h-40 object-cover" />
                            <div class="p-3 space-y-1 bg-white">
                                <div class="text-[10px] font-bold uppercase text-slate-400">{{ form.og_site_name }}</div>
                                <div class="text-xs font-extrabold text-slate-900 line-clamp-2">{{ form.og_title || form.site_title }}</div>
                                <div class="text-[11px] text-slate-500 line-clamp-2">{{ form.og_description || form.meta_description }}</div>
                            </div>
                        </div>
                    </section>

                    <!-- Statistik Sitemap & Checklist Kesehatan SEO -->
                    <section class="bg-white rounded-md border border-slate-200/90 p-5 shadow-2xs space-y-4">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                            Indeksasi Sitemap &amp; Kesehatan SEO
                        </h3>

                        <div class="grid grid-cols-2 gap-2.5 text-center">
                            <div class="p-3 rounded-sm bg-emerald-50/70 border border-emerald-200/70">
                                <div class="text-lg font-extrabold text-[#024425] tabular-nums">{{ seoStats.total_sitemap_urls }}</div>
                                <div class="text-[10px] font-bold text-slate-600">URL di /sitemap.xml</div>
                            </div>
                            <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                <div class="text-lg font-extrabold text-slate-900 tabular-nums">{{ seoStats.published_news }}</div>
                                <div class="text-[10px] font-bold text-slate-600">Berita Terindeks</div>
                            </div>
                        </div>

                        <ul class="space-y-2">
                            <li v-for="chk in seoChecklist" :key="chk.label" class="flex items-start gap-2 text-xs">
                                <CheckCircle2 v-if="chk.ok" class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                                <AlertTriangle v-else class="w-4 h-4 text-amber-500 shrink-0 mt-0.5" />
                                <span :class="chk.ok ? 'text-slate-700 font-medium' : 'text-amber-800 font-semibold'">
                                    {{ chk.label }}
                                </span>
                            </li>
                        </ul>
                    </section>
                </div>
            </div>
        </div>
    </AdminLayout>
</template>

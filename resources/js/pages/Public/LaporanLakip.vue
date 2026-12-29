<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { notify } from '@/lib/toast';
import {
    Home,
    ChevronRight,
    FileText,
    Search,
    Download,
    Eye,
    Calendar,
    FolderOpen,
    X,
    RotateCcw,
    ExternalLink,
} from 'lucide-vue-next';

interface ReportItem {
    id: string;
    category_slug: string;
    doc_type: string;
    title: string;
    slug: string;
    year: number;
    document_number: string;
    description: string;
    file_path: string | null;
    file_size_label: string;
    downloads_count: number;
}

interface Props {
    documents: ReportItem[];
}

const props = defineProps<Props>();

const localDocs = ref<ReportItem[]>(props.documents.map((d) => ({ ...d })));
const searchQuery = ref('');
const selectedYear = ref<number | 'Semua'>('Semua');
const previewDoc = ref<ReportItem | null>(null);

const availableYears = computed(() => {
    const set = new Set<number>();
    for (const d of localDocs.value) {
        set.add(d.year);
    }
    return Array.from(set).sort((a, b) => b - a);
});

const filteredDocs = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return localDocs.value.filter((d) => {
        const mYear = selectedYear.value === 'Semua' || d.year === selectedYear.value;
        const mQ =
            !q ||
            d.title.toLowerCase().includes(q) ||
            d.document_number.toLowerCase().includes(q) ||
            d.description.toLowerCase().includes(q);
        return mYear && mQ;
    });
});

const resetFilters = () => {
    searchQuery.value = '';
    selectedYear.value = 'Semua';
};

const extractGoogleDriveId = (url: string): string | null => {
    const m = url.match(/drive\.google\.com\/file\/d\/([a-zA-Z0-9_-]+)/);
    return m ? m[1] : null;
};

const toEmbedPreviewUrl = (raw?: string | null): string | null => {
    if (!raw) return null;
    const gId = extractGoogleDriveId(raw);
    if (gId) {
        return `https://drive.google.com/file/d/${gId}/preview`;
    }
    return raw;
};

const toDirectDownloadUrl = (raw?: string | null): string | null => {
    if (!raw) return null;
    const gId = extractGoogleDriveId(raw);
    if (gId) {
        return `https://drive.google.com/uc?export=download&id=${gId}`;
    }
    return raw;
};

const getCsrfToken = (): string => {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const handleDownload = async (doc: ReportItem) => {
    try {
        const res = await fetch(`/dokumen/${doc.id}/unduh`, {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'X-XSRF-TOKEN': getCsrfToken(),
            },
            credentials: 'same-origin',
        });
        if (res.ok) {
            const data = await res.json();
            doc.downloads_count = data.downloads_count ?? doc.downloads_count + 1;
        }
    } catch {
        // ignore
    }

    const dlUrl = toDirectDownloadUrl(doc.file_path);
    if (dlUrl) {
        window.open(dlUrl, '_blank', 'noopener,noreferrer');
        notify.success('Mengunduh LAKIP', `Berkas "${doc.title}" dibuka untuk diunduh.`);
    } else {
        notify.info('Berkas Sedang Disiapkan', 'Tautan berkas sedang dalam proses pembaruan.');
    }
};
</script>

<template>
    <Head>
        <title>LAKIP (Laporan Akuntabilitas Kinerja Instansi Pemerintah) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Unduh dan baca langsung dokumen resmi LAKIP (Laporan Akuntabilitas Kinerja Instansi Pemerintah) BAPPERIDA Kabupaten Pringsewu tahun 2018 hingga 2025 secara terbuka."
        />
    </Head>

    <PublicLayout title="Laporan LAKIP">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="text-slate-400">Laporan</span>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Laporan Akuntabilitas Kinerja (LAKIP)</span>
                </nav>
            </div>
        </div>

        <!-- Soft Editorial Header (Motif Tapis Lampung) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-13">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-2.5">
                <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                    Laporan &amp; Akuntabilitas Kinerja
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-3xl leading-tight">
                    Laporan Akuntabilitas Kinerja Instansi Pemerintah (LAKIP)
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-2xl leading-relaxed">
                    Akses, baca langsung, dan unduh arsip dokumen resmi LAKIP BAPPERIDA Kabupaten Pringsewu lintas tahun anggaran secara terbuka.
                </p>
            </div>
        </section>

        <!-- Main Content: Vertical Editorial Layout -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8">
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                    <!-- LEFT SIDEBAR -->
                    <aside class="lg:col-span-3 lg:sticky lg:top-24 space-y-5">
                        <div class="bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-3">
                            <label for="lakip-search" class="block text-xs font-extrabold text-[#024425]">
                                Cari Dokumen LAKIP
                            </label>
                            <div class="relative">
                                <Search class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                <input
                                    id="lakip-search"
                                    v-model="searchQuery"
                                    type="text"
                                    placeholder="Ketik judul atau tahun..."
                                    class="w-full pl-9 pr-3 py-2.5 rounded-xl border border-slate-200 bg-slate-50/80 focus:bg-white focus:border-[#006c3a] text-xs outline-none transition-colors"
                                />
                            </div>
                        </div>

                        <div class="bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="text-xs font-extrabold text-[#024425]">Tahun Laporan</span>
                                <button
                                    v-if="selectedYear !== 'Semua' || searchQuery"
                                    type="button"
                                    class="inline-flex items-center gap-1 text-[11px] font-semibold text-[#006c3a] hover:underline cursor-pointer"
                                    @click="resetFilters"
                                >
                                    <RotateCcw class="w-3 h-3" />
                                    <span>Reset</span>
                                </button>
                            </div>
                            <div class="flex flex-wrap lg:flex-col gap-1.5">
                                <button
                                    type="button"
                                    :class="[
                                        selectedYear === 'Semua'
                                            ? 'bg-[#024425] text-white font-bold'
                                            : 'bg-slate-50 text-slate-600 hover:bg-emerald-50 font-medium',
                                        'px-3.5 py-2 rounded-xl text-xs text-left transition-colors cursor-pointer',
                                    ]"
                                    @click="selectedYear = 'Semua'"
                                >
                                    Semua Tahun ({{ localDocs.length }})
                                </button>
                                <button
                                    v-for="yr in availableYears"
                                    :key="yr"
                                    type="button"
                                    :class="[
                                        selectedYear === yr
                                            ? 'bg-[#024425] text-white font-bold'
                                            : 'bg-slate-50 text-slate-600 hover:bg-emerald-50 font-medium',
                                        'px-3.5 py-2 rounded-xl text-xs text-left transition-colors cursor-pointer flex items-center justify-between',
                                    ]"
                                    @click="selectedYear = yr"
                                >
                                    <span>Tahun {{ yr }}</span>
                                    <span class="text-[11px] font-mono opacity-75">
                                        {{ localDocs.filter((d) => d.year === yr).length }}
                                    </span>
                                </button>
                            </div>
                        </div>

                        <div class="hidden lg:block bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-2.5">
                            <span class="block text-xs font-extrabold text-[#024425]">Laporan Indeks Lainnya</span>
                            <nav class="space-y-1">
                                <Link href="/laporan/iid" class="flex items-center justify-between px-3 py-2 rounded-xl text-xs font-semibold text-slate-600 hover:text-[#024425] hover:bg-emerald-50/70 transition-colors">
                                    <span>Indeks Inovasi Daerah</span>
                                    <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
                                </Link>
                                <Link href="/laporan/idsd" class="flex items-center justify-between px-3 py-2 rounded-xl text-xs font-semibold text-slate-600 hover:text-[#024425] hover:bg-emerald-50/70 transition-colors">
                                    <span>Indeks Daya Saing Daerah</span>
                                    <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
                                </Link>
                                <Link href="/laporan/ipkd" class="flex items-center justify-between px-3 py-2 rounded-xl text-xs font-semibold text-slate-600 hover:text-[#024425] hover:bg-emerald-50/70 transition-colors">
                                    <span>Indeks Pengelolaan Keuangan</span>
                                    <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
                                </Link>
                            </nav>
                        </div>
                    </aside>

                    <!-- RIGHT COLUMN: VERTICAL LIST -->
                    <section class="lg:col-span-9 space-y-4">
                        <div class="flex flex-wrap items-center justify-between gap-2 px-1">
                            <p class="text-xs text-slate-500">
                                Menampilkan <strong class="text-slate-800">{{ filteredDocs.length }}</strong> dari <strong class="text-slate-800">{{ localDocs.length }}</strong> dokumen LAKIP BAPPERIDA Kabupaten Pringsewu
                            </p>
                        </div>

                        <div v-if="filteredDocs.length > 0" class="space-y-4">
                            <article
                                v-for="doc in filteredDocs"
                                :key="doc.id"
                                class="group bg-white rounded-2xl border border-slate-200/80 shadow-2xs hover:shadow-md hover:border-[#006c3a]/40 transition-all p-5 sm:p-6"
                            >
                                <div class="flex flex-col sm:flex-row sm:items-start gap-5">
                                    <div class="w-12 h-14 rounded-xl bg-emerald-50/90 border border-emerald-200/70 text-[#024425] flex flex-col items-center justify-center shrink-0">
                                        <FileText class="w-5 h-5 text-[#006c3a]" />
                                        <span class="text-[9px] font-extrabold tracking-wider uppercase mt-0.5 text-[#024425]">LAKIP</span>
                                    </div>

                                    <div class="flex-1 min-w-0 space-y-2.5">
                                        <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
                                            <span class="font-extrabold text-[#006c3a] uppercase tracking-wider text-[11px]">
                                                {{ doc.doc_type }}
                                            </span>
                                            <span class="text-slate-300">•</span>
                                            <span class="inline-flex items-center gap-1 font-semibold text-slate-600">
                                                <Calendar class="w-3.5 h-3.5 text-slate-400" />
                                                Tahun {{ doc.year }}
                                            </span>
                                            <span class="text-slate-300">•</span>
                                            <span class="font-mono text-[11px] text-slate-500">
                                                {{ doc.document_number }}
                                            </span>
                                        </div>

                                        <h2 class="text-base sm:text-lg font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors leading-snug">
                                            {{ doc.title }}
                                        </h2>

                                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                            {{ doc.description }}
                                        </p>

                                        <div class="pt-3 mt-1 border-t border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                            <div class="flex items-center gap-3 text-[11px] font-medium text-slate-500">
                                                <span>Sumber: <strong class="text-slate-700">{{ doc.file_size_label }}</strong></span>
                                                <span class="text-slate-300">•</span>
                                                <span class="tabular-nums"><strong class="text-slate-700">{{ doc.downloads_count }}</strong> kali diunduh</span>
                                            </div>

                                            <div class="flex flex-wrap items-center gap-2">
                                                <button
                                                    type="button"
                                                    class="inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-xl border border-emerald-200 bg-emerald-50/80 hover:bg-emerald-100 text-[#024425] text-xs font-bold transition-colors cursor-pointer"
                                                    @click="previewDoc = doc"
                                                >
                                                    <Eye class="w-3.5 h-3.5 text-[#006c3a]" />
                                                    <span>Lihat Dokumen</span>
                                                </button>
                                                <button
                                                    type="button"
                                                    class="nav-gloss inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-xl bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-2xs transition-colors cursor-pointer"
                                                    @click="handleDownload(doc)"
                                                >
                                                    <Download class="w-3.5 h-3.5" />
                                                    <span>Unduh Laporan</span>
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </article>
                        </div>

                        <div v-else class="bg-white rounded-2xl border border-slate-200/80 p-12 text-center space-y-3">
                            <FolderOpen class="w-10 h-10 text-slate-300 mx-auto" />
                            <h3 class="text-sm font-extrabold text-slate-800">Laporan Tidak Ditemukan</h3>
                            <p class="text-xs text-slate-500">Ubah kata kunci pencarian atau pilih semua tahun.</p>
                        </div>
                    </section>
                </div>
            </div>
        </main>

        <!-- MODAL LEBAR PEMBACA DOKUMEN GOOGLE DRIVE / PDF (HEADER TAPIS) -->
        <Teleport to="body">
            <div
                v-if="previewDoc"
                class="fixed inset-0 z-[100] bg-slate-950/80 backdrop-blur-xs flex items-center justify-center p-2 sm:p-4"
                @click.self="previewDoc = null"
            >
                <div class="bg-white rounded-2xl border border-slate-200 shadow-2xl w-[96vw] max-w-7xl overflow-hidden flex flex-col h-[94vh]">
                    <div class="relative px-5 py-4 bg-[#024425] text-white overflow-hidden shrink-0">
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-30 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div
                            class="absolute inset-0 bg-gradient-to-r from-[#024425]/92 via-[#024425]/75 to-[#024425]/45 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="relative z-10 flex items-center justify-between gap-4">
                            <div class="min-w-0">
                                <span class="block text-[10px] font-bold uppercase tracking-wider text-emerald-300">
                                    Laporan {{ previewDoc.doc_type }} • Tahun {{ previewDoc.year }} • {{ previewDoc.document_number }}
                                </span>
                                <h3 class="text-sm sm:text-base font-extrabold truncate">{{ previewDoc.title }}</h3>
                            </div>
                            <div class="flex items-center gap-2 shrink-0">
                                <a
                                    v-if="previewDoc.file_path"
                                    :href="previewDoc.file_path"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-white/15 hover:bg-white/25 text-white text-xs font-bold"
                                >
                                    <ExternalLink class="w-3.5 h-3.5" />
                                    <span class="hidden sm:inline">Buka di Drive</span>
                                </a>
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-emerald-500 hover:bg-emerald-400 text-[#022c18] text-xs font-extrabold cursor-pointer"
                                    @click="handleDownload(previewDoc)"
                                >
                                    <Download class="w-3.5 h-3.5" />
                                    <span class="hidden sm:inline">Unduh</span>
                                </button>
                                <button
                                    type="button"
                                    class="p-1.5 rounded-lg bg-black/30 hover:bg-black/50 text-white cursor-pointer"
                                    @click="previewDoc = null"
                                >
                                    <X class="w-4 h-4" />
                                </button>
                            </div>
                        </div>
                    </div>

                    <iframe
                        v-if="toEmbedPreviewUrl(previewDoc.file_path)"
                        :src="toEmbedPreviewUrl(previewDoc.file_path)!"
                        :title="previewDoc.title"
                        class="w-full flex-1 bg-slate-100"
                        allow="autoplay"
                    />

                    <div v-else class="p-8 text-center text-sm text-slate-500 flex-1 flex items-center justify-center">
                        Pratinjau dokumen belum tersedia.
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

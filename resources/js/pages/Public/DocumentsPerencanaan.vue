<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { Head, Link, usePage } from '@inertiajs/vue3';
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
} from 'lucide-vue-next';

interface RegionalDocumentItem {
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
    documents: RegionalDocumentItem[];
}

const props = defineProps<Props>();
const page = usePage();

const localDocs = ref<RegionalDocumentItem[]>(props.documents.map((d) => ({ ...d })));
const searchQuery = ref('');
const selectedType = ref('Semua');
const selectedYear = ref<number | 'Semua'>('Semua');
const previewDoc = ref<RegionalDocumentItem | null>(null);

const syncTypeFromQuery = () => {
    if (typeof window === 'undefined') return;
    const params = new URLSearchParams(window.location.search);
    const jenis = params.get('jenis')?.trim();
    if (!jenis) return;
    const matched = localDocs.value.find(
        (d) => d.doc_type.toLowerCase() === jenis.toLowerCase()
    );
    if (matched) {
        selectedType.value = matched.doc_type;
    }
};

onMounted(() => {
    syncTypeFromQuery();
});

watch(
    () => page.url,
    () => {
        syncTypeFromQuery();
    }
);

const docTypes = computed(() => {
    const set = new Set<string>();
    for (const d of localDocs.value) {
        if (d.doc_type) set.add(d.doc_type);
    }
    return ['Semua', ...Array.from(set)];
});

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
        const mType = selectedType.value === 'Semua' || d.doc_type === selectedType.value;
        const mYear = selectedYear.value === 'Semua' || d.year === selectedYear.value;
        const mQ =
            !q ||
            d.title.toLowerCase().includes(q) ||
            d.document_number.toLowerCase().includes(q) ||
            d.description.toLowerCase().includes(q) ||
            d.doc_type.toLowerCase().includes(q);
        return mType && mYear && mQ;
    });
});

const resetFilters = () => {
    searchQuery.value = '';
    selectedType.value = 'Semua';
    selectedYear.value = 'Semua';
};

const getCsrfToken = (): string => {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const handleDownload = async (doc: RegionalDocumentItem) => {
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
        // ignore tracking error
    }

    if (doc.file_path) {
        const a = document.createElement('a');
        a.href = doc.file_path;
        a.download = `${doc.slug}.pdf`;
        document.body.appendChild(a);
        a.click();
        a.remove();
        notify.success('Mengunduh Dokumen', `Berkas "${doc.title}" sedang diunduh.`);
    } else {
        notify.info(
            'Berkas Digital Sedang Disiapkan',
            'Dokumen ini tercatat dalam katalog resmi. Berkas PDF sedang dalam proses unggah oleh admin BAPPERIDA.'
        );
    }
};
</script>

<template>
    <Head>
        <title>Dokumen Perencanaan Daerah - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Repositori resmi Dokumen Perencanaan Pembangunan Kabupaten Pringsewu: RPJPD, RPJMD, RKPD, Renstra, Renja, dan P-RKPD yang dapat dibaca dan diunduh secara terbuka."
        />
        <meta property="og:title" content="Dokumen Perencanaan Daerah - BAPPERIDA Kabupaten Pringsewu" />
    </Head>

    <PublicLayout title="Dokumen Perencanaan">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="text-slate-400">Dokumen</span>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Dokumen Perencanaan</span>
                </nav>
            </div>
        </div>

        <!-- Soft Editorial Header (Motif Tapis Lampung Halus) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-13">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-2.5">
                <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                    Arsip Resmi Perencanaan Pembangunan
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-3xl leading-tight">
                    Dokumen Perencanaan Daerah
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-2xl leading-relaxed">
                    Akses dan unduh dokumen induk perencanaan pembangunan Kabupaten Pringsewu secara terbuka.
                </p>
            </div>
        </section>

        <!-- Main Content: Vertical Editorial Layout di Desktop, Adaptif di Mobile -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8">
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                    <!-- LEFT SIDEBAR (Vertical Filter Panel — Sticky di Desktop, Ringkas di Mobile) -->
                    <aside class="lg:col-span-3 lg:sticky lg:top-24 space-y-5">
                        <!-- Pencarian -->
                        <div class="bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-3">
                            <label for="doc-search" class="block text-xs font-extrabold text-[#024425]">
                                Cari Dokumen
                            </label>
                            <div class="relative">
                                <Search class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                <input
                                    id="doc-search"
                                    v-model="searchQuery"
                                    type="text"
                                    placeholder="Ketik RKPD, RPJMD, Perda..."
                                    class="w-full pl-9 pr-3 py-2.5 rounded-xl border border-slate-200 bg-slate-50/80 focus:bg-white focus:border-[#006c3a] text-xs outline-none transition-colors"
                                />
                            </div>
                        </div>

                        <!-- Filter Vertikal Jenis Dokumen -->
                        <div class="bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="text-xs font-extrabold text-[#024425]">Jenis Dokumen</span>
                                <button
                                    v-if="selectedType !== 'Semua' || selectedYear !== 'Semua' || searchQuery"
                                    type="button"
                                    class="inline-flex items-center gap-1 text-[11px] font-semibold text-[#006c3a] hover:underline cursor-pointer"
                                    @click="resetFilters"
                                >
                                    <RotateCcw class="w-3 h-3" />
                                    <span>Reset</span>
                                </button>
                            </div>

                            <div class="flex flex-row lg:flex-col gap-1.5 overflow-x-auto pb-1 lg:pb-0">
                                <button
                                    v-for="t in docTypes"
                                    :key="t"
                                    type="button"
                                    :class="[
                                        selectedType === t
                                            ? 'bg-[#024425] text-white font-bold shadow-2xs'
                                            : 'bg-slate-50/80 hover:bg-emerald-50/70 text-slate-700 font-medium',
                                        'px-3.5 py-2 rounded-xl text-xs text-left whitespace-nowrap transition-colors cursor-pointer flex items-center justify-between gap-2',
                                    ]"
                                    @click="selectedType = t"
                                >
                                    <span>{{ t === 'Semua' ? 'Semua Jenis Dokumen' : t }}</span>
                                    <span
                                        v-if="t !== 'Semua'"
                                        :class="selectedType === t ? 'text-emerald-200' : 'text-slate-400'"
                                        class="text-[11px] font-mono tabular-nums"
                                    >
                                        {{ localDocs.filter((d) => d.doc_type === t).length }}
                                    </span>
                                </button>
                            </div>
                        </div>

                        <!-- Filter Vertikal Tahun -->
                        <div class="bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-3">
                            <span class="block text-xs font-extrabold text-[#024425]">Tahun Dokumen</span>
                            <div class="flex flex-wrap lg:flex-col gap-1.5">
                                <button
                                    type="button"
                                    :class="[
                                        selectedYear === 'Semua'
                                            ? 'bg-emerald-50 text-[#024425] border-emerald-200 font-bold'
                                            : 'bg-white text-slate-600 border-slate-200/80 hover:bg-slate-50 font-medium',
                                        'px-3 py-2 rounded-xl border text-xs text-left transition-colors cursor-pointer',
                                    ]"
                                    @click="selectedYear = 'Semua'"
                                >
                                    Semua Tahun
                                </button>
                                <button
                                    v-for="yr in availableYears"
                                    :key="yr"
                                    type="button"
                                    :class="[
                                        selectedYear === yr
                                            ? 'bg-emerald-50 text-[#024425] border-emerald-200 font-bold'
                                            : 'bg-white text-slate-600 border-slate-200/80 hover:bg-slate-50 font-medium',
                                        'px-3 py-2 rounded-xl border text-xs text-left transition-colors cursor-pointer flex items-center justify-between',
                                    ]"
                                    @click="selectedYear = yr"
                                >
                                    <span>Tahun {{ yr }}</span>
                                    <span class="text-[11px] font-mono text-slate-400 tabular-nums">
                                        {{ localDocs.filter((d) => d.year === yr).length }}
                                    </span>
                                </button>
                            </div>
                        </div>

                        <!-- Navigasi Cepat Kategori Lain -->
                        <div class="hidden lg:block bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 space-y-2.5">
                            <span class="block text-xs font-extrabold text-[#024425]">Kategori Dokumen Lainnya</span>
                            <nav class="space-y-1">
                                <Link
                                    href="/dokumen/kajian"
                                    class="flex items-center justify-between px-3 py-2 rounded-xl text-xs font-semibold text-slate-600 hover:text-[#024425] hover:bg-emerald-50/70 transition-colors"
                                >
                                    <span>Dokumen Kajian</span>
                                    <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
                                </Link>
                                <Link
                                    href="/dokumen/analisis"
                                    class="flex items-center justify-between px-3 py-2 rounded-xl text-xs font-semibold text-slate-600 hover:text-[#024425] hover:bg-emerald-50/70 transition-colors"
                                >
                                    <span>Dokumen Analisis</span>
                                    <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
                                </Link>
                            </nav>
                        </div>
                    </aside>

                    <!-- RIGHT COLUMN: VERTICAL DOCUMENT LIST STACK -->
                    <section class="lg:col-span-9 space-y-4">
                        <!-- Summary Strip -->
                        <div class="flex flex-wrap items-center justify-between gap-2 px-1">
                            <p class="text-xs text-slate-500">
                                Menampilkan <strong class="text-slate-800">{{ filteredDocs.length }}</strong> dari <strong class="text-slate-800">{{ localDocs.length }}</strong> dokumen perencanaan daerah
                            </p>
                            <span v-if="selectedType !== 'Semua' || selectedYear !== 'Semua'" class="text-xs font-semibold text-[#006c3a]">
                                Filter aktif: {{ selectedType !== 'Semua' ? selectedType : '' }} {{ selectedYear !== 'Semua' ? `Tahun ${selectedYear}` : '' }}
                            </span>
                        </div>

                        <!-- Vertical Document Cards -->
                        <div v-if="filteredDocs.length > 0" class="space-y-4">
                            <article
                                v-for="doc in filteredDocs"
                                :key="doc.id"
                                class="group bg-white rounded-2xl border border-slate-200/80 shadow-2xs hover:shadow-md hover:border-[#006c3a]/40 transition-all p-5 sm:p-6"
                            >
                                <div class="flex flex-col sm:flex-row sm:items-start gap-5">
                                    <!-- Soft Left Document Emblem -->
                                    <div class="w-12 h-14 rounded-xl bg-emerald-50/90 border border-emerald-200/70 text-[#024425] flex flex-col items-center justify-center shrink-0">
                                        <FileText class="w-5 h-5 text-[#006c3a]" />
                                        <span class="text-[9px] font-extrabold tracking-wider uppercase mt-0.5 text-[#024425]">PDF</span>
                                    </div>

                                    <!-- Main Vertical Content -->
                                    <div class="flex-1 min-w-0 space-y-2.5">
                                        <!-- Meta Row -->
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

                                        <!-- Title -->
                                        <h2 class="text-base sm:text-lg font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors leading-snug">
                                            {{ doc.title }}
                                        </h2>

                                        <!-- Description -->
                                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                            {{ doc.description }}
                                        </p>

                                        <!-- Footer Info & Actions -->
                                        <div class="pt-3 mt-1 border-t border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                            <div class="flex items-center gap-3 text-[11px] font-medium text-slate-500">
                                                <span>Ukuran: <strong class="text-slate-700">{{ doc.file_size_label }}</strong></span>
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
                                                    <span>Unduh Dokumen {{ doc.doc_type }}</span>
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </article>
                        </div>

                        <!-- Empty State -->
                        <div
                            v-else
                            class="bg-white rounded-2xl border border-slate-200/80 p-12 text-center space-y-3"
                        >
                            <FolderOpen class="w-10 h-10 text-slate-300 mx-auto" />
                            <h3 class="text-sm font-extrabold text-slate-800">Dokumen Tidak Ditemukan</h3>
                            <p class="text-xs text-slate-500 max-w-sm mx-auto">
                                Tidak ada dokumen perencanaan yang cocok dengan kata kunci atau filter yang dipilih.
                            </p>
                            <button
                                type="button"
                                class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-emerald-50 text-[#024425] text-xs font-bold hover:bg-emerald-100 cursor-pointer"
                                @click="resetFilters"
                            >
                                <RotateCcw class="w-3.5 h-3.5" />
                                <span>Tampilkan Semua Dokumen</span>
                            </button>
                        </div>
                    </section>
                </div>
            </div>
        </main>

        <!-- MODAL LIHAT DOKUMEN (PEMBACA PDF INLINE) -->
        <Teleport to="body">
            <div
                v-if="previewDoc"
                class="fixed inset-0 z-[100] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="previewDoc = null"
            >
                <div class="bg-white rounded-2xl border border-slate-200 shadow-2xl w-full max-w-5xl overflow-hidden flex flex-col max-h-[92vh]">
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
                                    {{ previewDoc.doc_type }} • Tahun {{ previewDoc.year }} • {{ previewDoc.document_number }}
                                </span>
                                <h3 class="text-sm sm:text-base font-extrabold truncate">{{ previewDoc.title }}</h3>
                            </div>
                            <div class="flex items-center gap-2 shrink-0">
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-white/15 hover:bg-white/25 text-white text-xs font-bold cursor-pointer"
                                    @click="handleDownload(previewDoc)"
                                >
                                    <Download class="w-3.5 h-3.5" />
                                    <span class="hidden sm:inline">Unduh PDF</span>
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
                        v-if="previewDoc.file_path"
                        :src="previewDoc.file_path"
                        :title="previewDoc.title"
                        class="w-full h-[76vh] bg-slate-100"
                    />

                    <div v-else class="p-8 sm:p-10 overflow-y-auto space-y-5 bg-slate-50/60">
                        <div class="bg-white rounded-2xl border border-slate-200/80 p-6 space-y-4">
                            <div class="flex flex-wrap items-center gap-2 text-xs">
                                <span class="px-2.5 py-1 rounded-lg bg-emerald-50 text-[#024425] font-extrabold">{{ previewDoc.doc_type }}</span>
                                <span class="font-semibold text-slate-600">Tahun {{ previewDoc.year }}</span>
                                <span class="text-slate-300">•</span>
                                <span class="font-mono text-slate-500">{{ previewDoc.document_number }}</span>
                            </div>
                            <h4 class="text-lg font-extrabold text-[#024425]">{{ previewDoc.title }}</h4>
                            <p class="text-sm text-slate-700 leading-relaxed">{{ previewDoc.description }}</p>
                            <div class="pt-3 border-t border-slate-100 text-xs text-slate-500 flex flex-wrap gap-4">
                                <span>Ukuran Berkas: <strong class="text-slate-800">{{ previewDoc.file_size_label }}</strong></span>
                                <span>Total Unduhan: <strong class="text-slate-800">{{ previewDoc.downloads_count }} kali</strong></span>
                            </div>
                        </div>
                        <div class="rounded-xl bg-amber-50 border border-amber-200/80 p-4 text-xs text-amber-900">
                            Berkas PDF digital untuk dokumen ini belum diunggah di panel administrator. Setelah berkas PDF diunggah melalui <strong>/admin/dokumen</strong>, dokumen akan langsung tampil dan dapat dibaca penuh di jendela ini.
                        </div>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

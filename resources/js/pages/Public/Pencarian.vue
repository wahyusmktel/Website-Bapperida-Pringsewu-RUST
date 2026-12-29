<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Head, Link, router } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    Search,
    ArrowRight,
    FileSearch,
    X,
} from 'lucide-vue-next';

interface SearchResultItem {
    category: string;
    category_key: string;
    title: string;
    snippet: string;
    url: string;
    meta: string;
}

interface Props {
    query: string;
    results: SearchResultItem[];
}

const props = defineProps<Props>();

const searchInput = ref(props.query || '');
const activeFilter = ref<string>('all');

watch(
    () => props.query,
    (val) => {
        searchInput.value = val || '';
        activeFilter.value = 'all';
    }
);

const filterTabs = computed(() => [
    { key: 'all', label: 'Semua Hasil', count: props.results.length },
    { key: 'halaman', label: 'Halaman & Layanan', count: props.results.filter((r) => r.category_key === 'halaman').length },
    { key: 'dokumen', label: 'Dokumen & Laporan', count: props.results.filter((r) => r.category_key === 'dokumen').length },
    { key: 'berita', label: 'Berita & Podcast', count: props.results.filter((r) => r.category_key === 'berita').length },
    { key: 'riset', label: 'Riset, Potensi & Prioritas', count: props.results.filter((r) => r.category_key === 'riset').length },
    { key: 'agenda', label: 'Agenda', count: props.results.filter((r) => r.category_key === 'agenda').length },
]);

const filteredResults = computed(() => {
    if (activeFilter.value === 'all') return props.results;
    return props.results.filter((r) => r.category_key === activeFilter.value);
});

const submitSearch = () => {
    const q = searchInput.value.trim();
    if (!q) return;
    router.get('/pencarian', { q }, { preserveState: false });
};

const escapeHtml = (str: string) =>
    str
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');

const highlightText = (text: string): string => {
    const safe = escapeHtml(text || '');
    const terms = (props.query || '')
        .trim()
        .split(/\s+/)
        .filter((t) => t.length >= 2)
        .map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    if (terms.length === 0) return safe;
    const rx = new RegExp(`(${terms.join('|')})`, 'gi');
    return safe.replace(rx, '<mark class="bg-emerald-100 text-[#024425] font-bold px-0.5 rounded-xs">$1</mark>');
};
</script>

<template>
    <Head>
        <title>{{ props.query ? `Hasil Pencarian "${props.query}"` : 'Pencarian Portal' }} - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Pencarian cepat seluruh informasi, dokumen perencanaan, berita, agenda, layanan publik, dan data riset BAPPERIDA Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Pencarian Portal">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-6xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Pencarian Data</span>
                </nav>
            </div>
        </div>

        <!-- Google-Style Clean Search Header -->
        <section class="bg-white border-b border-slate-200/80 py-8 sm:py-10">
            <div class="max-w-4xl mx-auto px-4 sm:px-8 space-y-5">
                <div class="space-y-1">
                    <span class="text-[11px] font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                        Pencarian Terpadu Portal BAPPERIDA
                    </span>
                    <h1 class="text-xl sm:text-3xl font-extrabold text-[#024425] tracking-tight">
                        Temukan Informasi, Dokumen &amp; Layanan
                    </h1>
                </div>

                <form @submit.prevent="submitSearch" class="relative">
                    <div class="flex items-center bg-slate-50 hover:bg-white focus-within:bg-white border-2 border-slate-200 focus-within:border-[#006c3a] rounded-xl p-1.5 shadow-xs transition-all">
                        <Search class="w-5 h-5 text-[#006c3a] ml-3 shrink-0" />
                        <input
                            v-model="searchInput"
                            type="text"
                            placeholder="Ketik kata kunci (contoh: RKPD, stunting, berita, IKM, LAKIP, pejabat)..."
                            class="w-full bg-transparent px-3 py-2 text-sm text-slate-900 placeholder-slate-400 outline-none"
                        />
                        <button
                            v-if="searchInput"
                            type="button"
                            aria-label="Hapus kata kunci"
                            class="p-1.5 text-slate-400 hover:text-slate-600 cursor-pointer"
                            @click="searchInput = ''"
                        >
                            <X class="w-4 h-4" />
                        </button>
                        <button
                            type="submit"
                            class="px-5 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold inline-flex items-center gap-1.5 transition-colors cursor-pointer shrink-0"
                        >
                            <span>Cari</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </form>

                <!-- Category Filter Pills -->
                <div v-if="props.results.length > 0" class="flex flex-wrap items-center gap-2 pt-1">
                    <button
                        v-for="tab in filterTabs.filter((t) => t.key === 'all' || t.count > 0)"
                        :key="tab.key"
                        type="button"
                        :class="[
                            activeFilter === tab.key
                                ? 'bg-[#024425] text-white border-[#024425]'
                                : 'bg-slate-50 text-slate-600 border-slate-200 hover:bg-emerald-50 hover:text-[#024425]',
                            'px-3.5 py-1.5 rounded-full border text-xs font-bold transition-colors cursor-pointer inline-flex items-center gap-1.5',
                        ]"
                        @click="activeFilter = tab.key"
                    >
                        <span>{{ tab.label }}</span>
                        <span class="text-[10px] opacity-75 font-mono">({{ tab.count }})</span>
                    </button>
                </div>
            </div>
        </section>

        <!-- Search Results Body -->
        <main class="py-10 bg-[#F8FAFC] min-h-[50vh]">
            <div class="max-w-4xl mx-auto px-4 sm:px-8 space-y-5">
                <p v-if="props.query" class="text-xs text-slate-500">
                    Menampilkan <strong class="text-slate-800">{{ filteredResults.length }}</strong> hasil untuk kata kunci
                    <strong class="text-[#024425]">"{{ props.query }}"</strong>
                </p>

                <div v-if="filteredResults.length > 0" class="space-y-3.5">
                    <Link
                        v-for="(item, idx) in filteredResults"
                        :key="`${item.url}-${idx}`"
                        :href="item.url"
                        class="group block bg-white rounded-xl border border-slate-200/85 hover:border-[#006c3a]/45 hover:shadow-md p-5 transition-all"
                    >
                        <div class="flex flex-wrap items-center gap-2 text-[11px] mb-1.5">
                            <span class="px-2 py-0.5 rounded-md bg-emerald-50 border border-emerald-200/70 font-bold text-[#024425]">
                                {{ item.category }}
                            </span>
                            <span class="text-slate-400 font-mono truncate">{{ item.url }}</span>
                            <span v-if="item.meta && item.meta !== item.url" class="text-slate-300">•</span>
                            <span v-if="item.meta && item.meta !== item.url" class="text-slate-500 font-medium">
                                {{ item.meta }}
                            </span>
                        </div>
                        <h2
                            class="text-base sm:text-lg font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors leading-snug"
                            v-html="highlightText(item.title)"
                        />
                        <p
                            v-if="item.snippet"
                            class="text-xs sm:text-sm text-slate-600 leading-relaxed mt-1.5"
                            v-html="highlightText(item.snippet)"
                        />
                    </Link>
                </div>

                <div
                    v-else-if="props.query"
                    class="bg-white rounded-2xl border border-slate-200/80 p-12 text-center space-y-3"
                >
                    <FileSearch class="w-10 h-10 text-slate-300 mx-auto" />
                    <h3 class="text-base font-extrabold text-slate-800">
                        Tidak ditemukan hasil untuk "{{ props.query }}"
                    </h3>
                    <p class="text-xs sm:text-sm text-slate-500 max-w-md mx-auto">
                        Coba gunakan kata kunci yang lebih singkat atau umum seperti <strong>RKPD</strong>, <strong>RPJMD</strong>, <strong>Stunting</strong>, <strong>LAKIP</strong>, <strong>Berita</strong>, atau <strong>PPID</strong>.
                    </p>
                </div>

                <div
                    v-else
                    class="bg-white rounded-2xl border border-slate-200/80 p-12 text-center space-y-2"
                >
                    <Search class="w-9 h-9 text-slate-300 mx-auto" />
                    <h3 class="text-sm font-extrabold text-slate-800">Ketik kata kunci untuk mulai mencari</h3>
                    <p class="text-xs text-slate-500">
                        Pencarian mencakup berita, dokumen perencanaan, laporan indeks, agenda, layanan publik, profil, dan data riset daerah.
                    </p>
                </div>
            </div>
        </main>
    </PublicLayout>
</template>

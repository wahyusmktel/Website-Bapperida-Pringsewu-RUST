<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    Calendar,
    Eye,
    ArrowRight,
    Search,
    Flame,
    Newspaper,
    FolderOpen,
    X,
} from 'lucide-vue-next';

interface CategoryItem {
    id: string;
    name: string;
    code: string;
    slug: string;
    description: string | null;
    color: string;
    articles_count: number;
}

interface ArticleCard {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    featured_image: string | null;
    published_at: string;
    views_count: number;
    is_featured: boolean;
    category_name: string;
    category_code: string;
    category_slug: string;
}

interface TrendingCard {
    id: string;
    title: string;
    slug: string;
    featured_image: string | null;
    published_at: string;
    views_count: number;
    category_code: string;
    category_slug: string;
}

interface Props {
    activeCategory: CategoryItem | null;
    categories: CategoryItem[];
    articles: ArticleCard[];
    trendingNews: TrendingCard[];
    totalAllCount: number;
}

const props = defineProps<Props>();

const searchQuery = ref('');

const pageTitle = computed(() => {
    if (props.activeCategory) {
        return `Berita Bidang ${props.activeCategory.code} — ${props.activeCategory.name}`;
    }
    return 'Warta & Publikasi 6 Bidang';
});

const pageDescription = computed(() => {
    if (props.activeCategory) {
        return (
            props.activeCategory.description ||
            `Daftar berita dan publikasi resmi Bidang ${props.activeCategory.name} (${props.activeCategory.code}) BAPPERIDA Kabupaten Pringsewu.`
        );
    }
    return 'Arsip berita dan publikasi resmi 6 bidang BAPPERIDA Kabupaten Pringsewu: Sekretariat/Umum, PPE, PPM, PSDA, IPW, dan RIDA.';
});

const filteredArticles = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return props.articles;
    return props.articles.filter(
        (a) =>
            a.title.toLowerCase().includes(q) ||
            a.excerpt.toLowerCase().includes(q) ||
            a.category_code.toLowerCase().includes(q) ||
            a.category_name.toLowerCase().includes(q)
    );
});

const leadArticle = computed(() => (filteredArticles.value.length > 0 ? filteredArticles.value[0] : null));
const gridArticles = computed(() => (filteredArticles.value.length > 1 ? filteredArticles.value.slice(1) : []));

const formatDate = (raw: string): string => {
    try {
        const d = new Date(raw);
        if (Number.isNaN(d.getTime())) return raw;
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'long',
            year: 'numeric',
        }).format(d);
    } catch {
        return raw;
    }
};
</script>

<template>
    <Head>
        <title>{{ pageTitle }} - BAPPERIDA Kabupaten Pringsewu</title>
        <meta name="description" :content="pageDescription" />
        <meta property="og:title" :content="`${pageTitle} - BAPPERIDA Kabupaten Pringsewu`" />
        <meta property="og:description" :content="pageDescription" />
    </Head>

    <PublicLayout :title="pageTitle">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <Link
                        href="/berita"
                        :class="[
                            activeCategory ? 'hover:text-[#024425] font-medium' : 'text-[#024425] font-bold',
                            'transition-colors',
                        ]"
                    >
                        Warta & Berita
                    </Link>
                    <template v-if="activeCategory">
                        <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                        <span class="font-bold text-[#024425]" aria-current="page">
                            {{ activeCategory.code }} — {{ activeCategory.name }}
                        </span>
                    </template>
                </nav>
            </div>
        </div>

        <!-- Editorial Header with Soft Tapis Pringsewu Background -->
        <section class="relative overflow-hidden border-b border-slate-200/80 py-10 sm:py-12">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-35 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div
                class="absolute inset-0 bg-gradient-to-b from-white/95 via-white/85 to-[#F8FAFC]/95 pointer-events-none"
                aria-hidden="true"
            />

            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-6">
                <div class="flex flex-col lg:flex-row lg:items-end justify-between gap-5">
                    <div class="space-y-2 max-w-3xl">
                        <div class="flex items-center gap-2">
                            <span
                                v-if="activeCategory"
                                class="px-2.5 py-0.5 rounded-xs bg-[#024425] text-white text-[11px] font-extrabold uppercase tracking-wider"
                            >
                                Bidang {{ activeCategory.code }}
                            </span>
                            <span class="inline-flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.14em] text-[#006c3a]">
                                <Newspaper class="w-3.5 h-3.5" />
                                <span>Publikasi Resmi BAPPERIDA</span>
                            </span>
                        </div>
                        <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                            {{ activeCategory ? activeCategory.name : 'Warta & Publikasi 6 Bidang' }}
                        </h1>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            {{ pageDescription }}
                        </p>
                    </div>

                    <!-- Search Box -->
                    <div class="relative w-full lg:w-80 shrink-0">
                        <Search class="w-4 h-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari judul atau topik berita..."
                            class="w-full pl-10 pr-9 py-2.5 rounded-md bg-white border border-slate-300 text-xs sm:text-sm text-slate-800 placeholder:text-slate-400 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none shadow-2xs"
                        />
                        <button
                            v-if="searchQuery"
                            type="button"
                            aria-label="Hapus pencarian"
                            class="absolute right-2.5 top-1/2 -translate-y-1/2 p-1 text-slate-400 hover:text-slate-700 cursor-pointer"
                            @click="searchQuery = ''"
                        >
                            <X class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </div>

                <!-- 6 Bidang Category Navigation Bar -->
                <div class="flex items-center gap-1.5 overflow-x-auto pb-1 text-xs">
                    <Link
                        href="/berita"
                        :class="[
                            !activeCategory
                                ? 'bg-[#024425] text-white border-[#024425]'
                                : 'bg-white text-slate-700 border-slate-300/80 hover:border-[#006c3a] hover:text-[#024425]',
                            'px-3.5 py-2 rounded-sm border font-bold transition-all whitespace-nowrap inline-flex items-center gap-1.5',
                        ]"
                    >
                        <span>Semua Bidang</span>
                        <span
                            :class="[
                                !activeCategory ? 'bg-white/15 text-emerald-200' : 'bg-slate-100 text-slate-500',
                                'text-[10px] px-1.5 py-0.5 rounded-xs font-extrabold tabular-nums',
                            ]"
                        >
                            {{ totalAllCount }}
                        </span>
                    </Link>

                    <Link
                        v-for="cat in categories"
                        :key="cat.id"
                        :href="`/berita/${cat.slug}`"
                        :class="[
                            activeCategory?.slug === cat.slug
                                ? 'bg-[#024425] text-white border-[#024425]'
                                : 'bg-white text-slate-700 border-slate-300/80 hover:border-[#006c3a] hover:text-[#024425]',
                            'px-3.5 py-2 rounded-sm border font-semibold transition-all whitespace-nowrap inline-flex items-center gap-1.5',
                        ]"
                    >
                        <span :class="activeCategory?.slug === cat.slug ? 'text-emerald-300 font-extrabold' : 'text-[#006c3a] font-extrabold'">
                            {{ cat.code }}
                        </span>
                        <span class="opacity-40">•</span>
                        <span>{{ cat.name }}</span>
                        <span
                            :class="[
                                activeCategory?.slug === cat.slug ? 'bg-white/15 text-emerald-200' : 'bg-slate-100 text-slate-500',
                                'text-[10px] px-1.5 py-0.5 rounded-xs font-extrabold tabular-nums',
                            ]"
                        >
                            {{ cat.articles_count }}
                        </span>
                    </Link>
                </div>
            </div>
        </section>

        <!-- Main News Listing + Sidebar -->
        <section class="bg-[#F8FAFC] py-10 sm:py-12">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                <!-- LEFT: ARTICLES (8 cols) -->
                <div class="lg:col-span-8 space-y-6">
                    <!-- Empty State -->
                    <div
                        v-if="filteredArticles.length === 0"
                        class="bg-white rounded-md border border-slate-200/90 p-12 text-center space-y-3"
                    >
                        <FolderOpen class="w-10 h-10 text-slate-300 mx-auto" />
                        <h2 class="text-base font-bold text-slate-800">
                            Belum Ada Berita Ditemukan
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-500 max-w-md mx-auto">
                            {{
                                searchQuery
                                    ? `Tidak ada berita yang cocok dengan kata kunci "${searchQuery}".`
                                    : 'Belum ada berita terbit pada kategori bidang ini.'
                            }}
                        </p>
                        <div class="pt-2">
                            <button
                                v-if="searchQuery"
                                type="button"
                                class="px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                                @click="searchQuery = ''"
                            >
                                Reset Pencarian
                            </button>
                            <Link
                                v-else
                                href="/berita"
                                class="inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold"
                            >
                                <span>Lihat Semua Berita</span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                        </div>
                    </div>

                    <template v-else>
                        <!-- Lead Article Card -->
                        <article
                            v-if="leadArticle"
                            class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden group"
                        >
                            <div class="relative aspect-[16/9] bg-slate-900 overflow-hidden">
                                <Link :href="`/berita/${leadArticle.slug}`" class="block w-full h-full">
                                    <img
                                        :src="leadArticle.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                        :alt="leadArticle.title"
                                        class="w-full h-full object-cover group-hover:scale-[1.03] transition-transform duration-700 ease-out"
                                    />
                                </Link>
                                <div class="absolute inset-0 bg-gradient-to-t from-slate-950/75 via-slate-950/15 to-transparent pointer-events-none" />

                                <div class="absolute top-4 left-4 flex items-center gap-2">
                                    <Link
                                        :href="`/berita/${leadArticle.category_slug}`"
                                        class="px-2.5 py-1 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-extrabold uppercase tracking-wider transition-colors"
                                    >
                                        {{ leadArticle.category_code }}
                                    </Link>
                                    <Link
                                        :href="`/berita/${leadArticle.category_slug}`"
                                        class="px-2.5 py-1 rounded-xs bg-white/95 text-[#024425] text-[11px] font-bold hover:bg-emerald-50 transition-colors"
                                    >
                                        {{ leadArticle.category_name }}
                                    </Link>
                                </div>

                                <div class="absolute bottom-3.5 left-4 right-4 flex items-center justify-between text-[11px] font-medium text-white/90">
                                    <span class="inline-flex items-center gap-1.5">
                                        <Calendar class="w-3.5 h-3.5 text-emerald-300" />
                                        {{ formatDate(leadArticle.published_at) }}
                                    </span>
                                    <span class="inline-flex items-center gap-1.5">
                                        <Eye class="w-3.5 h-3.5 text-emerald-300" />
                                        {{ leadArticle.views_count }} dibaca
                                    </span>
                                </div>
                            </div>

                            <div class="p-6 space-y-3">
                                <h2 class="text-xl sm:text-2xl font-extrabold text-slate-900 leading-snug group-hover:text-[#024425] transition-colors">
                                    <Link :href="`/berita/${leadArticle.slug}`">
                                        {{ leadArticle.title }}
                                    </Link>
                                </h2>
                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed text-justify">
                                    {{ leadArticle.excerpt }}
                                </p>
                                <div class="pt-3 border-t border-slate-100 flex items-center justify-between">
                                    <span class="text-[11px] font-semibold text-slate-400">
                                        Berita Terbaru {{ activeCategory ? `Bidang ${activeCategory.code}` : 'BAPPERIDA' }}
                                    </span>
                                    <Link
                                        :href="`/berita/${leadArticle.slug}`"
                                        class="inline-flex items-center gap-1.5 text-xs font-bold text-[#024425] hover:text-[#006c3a]"
                                    >
                                        <span>Baca Selengkapnya</span>
                                        <ArrowRight class="w-3.5 h-3.5" />
                                    </Link>
                                </div>
                            </div>
                        </article>

                        <!-- Remaining Articles Grid -->
                        <div v-if="gridArticles.length > 0" class="grid grid-cols-1 sm:grid-cols-2 gap-5">
                            <article
                                v-for="art in gridArticles"
                                :key="art.id"
                                class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col group"
                            >
                                <div class="relative aspect-[16/10] bg-slate-100 overflow-hidden">
                                    <Link :href="`/berita/${art.slug}`" class="block w-full h-full">
                                        <img
                                            :src="art.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                            :alt="art.title"
                                            loading="lazy"
                                            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                                        />
                                    </Link>
                                    <Link
                                        :href="`/berita/${art.category_slug}`"
                                        class="absolute top-3 left-3 px-2 py-0.5 rounded-xs bg-[#024425]/95 hover:bg-[#006c3a] text-white text-[10px] font-extrabold uppercase tracking-wider transition-colors"
                                    >
                                        {{ art.category_code }}
                                    </Link>
                                </div>

                                <div class="p-4 sm:p-5 flex-1 flex flex-col justify-between gap-3">
                                    <div class="space-y-2">
                                        <div class="flex items-center gap-2 text-[11px] text-slate-400">
                                            <span>{{ formatDate(art.published_at) }}</span>
                                            <span>•</span>
                                            <span class="inline-flex items-center gap-1">
                                                <Eye class="w-3 h-3" /> {{ art.views_count }}
                                            </span>
                                        </div>
                                        <h3 class="text-sm sm:text-[15px] font-extrabold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                            <Link :href="`/berita/${art.slug}`">
                                                {{ art.title }}
                                            </Link>
                                        </h3>
                                        <p class="text-xs text-slate-600 leading-relaxed line-clamp-3">
                                            {{ art.excerpt }}
                                        </p>
                                    </div>

                                    <div class="pt-3 border-t border-slate-100 flex items-center justify-between">
                                        <Link
                                            :href="`/berita/${art.category_slug}`"
                                            class="text-[11px] font-semibold text-[#006c3a] hover:underline truncate max-w-[140px]"
                                        >
                                            {{ art.category_name }}
                                        </Link>
                                        <Link
                                            :href="`/berita/${art.slug}`"
                                            class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:text-[#006c3a] shrink-0"
                                        >
                                            <span>Baca</span>
                                            <ArrowRight class="w-3 h-3" />
                                        </Link>
                                    </div>
                                </div>
                            </article>
                        </div>
                    </template>
                </div>

                <!-- RIGHT SIDEBAR (4 cols) -->
                <aside class="lg:col-span-4 space-y-6 lg:sticky lg:top-24">
                    <!-- Sedang Tren -->
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <div class="px-5 py-4 border-b border-slate-100 flex items-center gap-2">
                            <Flame class="w-4 h-4 text-[#006c3a]" />
                            <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Sedang Tren
                            </h2>
                        </div>
                        <ul class="divide-y divide-slate-100">
                            <li
                                v-for="(item, idx) in trendingNews"
                                :key="item.id"
                                class="p-4 flex items-start gap-3 hover:bg-emerald-50/40 transition-colors group"
                            >
                                <span class="w-7 h-7 rounded-sm bg-[#024425]/8 text-[#024425] font-extrabold text-xs flex items-center justify-center shrink-0 tabular-nums">
                                    0{{ idx + 1 }}
                                </span>
                                <div class="min-w-0 flex-1 space-y-1">
                                    <div class="flex items-center gap-1.5 text-[10px]">
                                        <Link
                                            :href="`/berita/${item.category_slug}`"
                                            class="font-extrabold text-[#006c3a] uppercase hover:underline"
                                        >
                                            {{ item.category_code }}
                                        </Link>
                                        <span class="text-slate-300">•</span>
                                        <span class="inline-flex items-center gap-0.5 text-slate-400">
                                            <Eye class="w-3 h-3" /> {{ item.views_count }}
                                        </span>
                                    </div>
                                    <h3 class="text-xs font-bold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                        <Link :href="`/berita/${item.slug}`">
                                            {{ item.title }}
                                        </Link>
                                    </h3>
                                </div>
                            </li>
                        </ul>
                    </div>

                    <!-- Direktori 6 Bidang -->
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <div class="px-5 py-4 border-b border-slate-100">
                            <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Kategori 6 Bidang
                            </h2>
                        </div>
                        <ul class="divide-y divide-slate-100">
                            <li v-for="cat in categories" :key="`side-${cat.id}`">
                                <Link
                                    :href="`/berita/${cat.slug}`"
                                    :class="[
                                        activeCategory?.slug === cat.slug
                                            ? 'bg-emerald-50 text-[#024425] font-bold'
                                            : 'text-slate-700 hover:bg-slate-50 hover:text-[#024425] font-medium',
                                        'px-5 py-3 flex items-center justify-between gap-2 text-xs transition-colors',
                                    ]"
                                >
                                    <span class="truncate">
                                        <strong class="text-[#006c3a] mr-1.5">{{ cat.code }}</strong>
                                        {{ cat.name }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-600 text-[10px] font-extrabold tabular-nums shrink-0">
                                        {{ cat.articles_count }}
                                    </span>
                                </Link>
                            </li>
                        </ul>
                    </div>
                </aside>
            </div>
        </section>
    </PublicLayout>
</template>

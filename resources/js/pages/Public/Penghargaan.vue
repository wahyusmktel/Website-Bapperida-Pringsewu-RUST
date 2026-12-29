<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    Award as AwardIcon,
    Calendar,
    Building2,
    MapPin,
    Search,
    X,
    RotateCcw,
} from 'lucide-vue-next';

interface AwardItem {
    id: string;
    name: string;
    slug: string;
    year: number;
    award_date: string;
    category: string;
    organizer: string;
    location: string | null;
    description: string;
    image_path: string | null;
}

interface Props {
    awards: AwardItem[];
}

const props = defineProps<Props>();

const selectedYear = ref<number | 'Semua'>('Semua');
const selectedCategory = ref('Semua');
const searchQuery = ref('');
const selectedAward = ref<AwardItem | null>(null);

onMounted(() => {
    if (typeof window === 'undefined') return;
    const itemId = new URLSearchParams(window.location.search).get('item')?.trim();
    if (itemId) {
        const found = props.awards.find((a) => a.id === itemId);
        if (found) {
            selectedAward.value = found;
        }
    }
});

const availableYears = computed(() => {
    const set = new Set<number>();
    for (const a of props.awards) {
        set.add(a.year);
    }
    return Array.from(set).sort((a, b) => b - a);
});

const categories = computed(() => {
    const set = new Set<string>();
    for (const a of props.awards) {
        if (a.category) set.add(a.category);
    }
    return ['Semua', ...Array.from(set)];
});

const filteredAwards = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.awards.filter((a) => {
        const mY = selectedYear.value === 'Semua' || a.year === selectedYear.value;
        const mC = selectedCategory.value === 'Semua' || a.category === selectedCategory.value;
        const mQ =
            !q ||
            a.name.toLowerCase().includes(q) ||
            a.organizer.toLowerCase().includes(q) ||
            a.category.toLowerCase().includes(q) ||
            a.description.toLowerCase().includes(q);
        return mY && mC && mQ;
    });
});

const resetFilters = () => {
    selectedYear.value = 'Semua';
    selectedCategory.value = 'Semua';
    searchQuery.value = '';
};

const formatDateId = (raw: string) => {
    if (!raw) return '-';
    const d = new Date(raw);
    if (Number.isNaN(d.getTime())) return raw;
    return d.toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric' });
};
</script>

<template>
    <Head>
        <title>Penghargaan &amp; Prestasi Daerah - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Daftar resmi prestasi dan penghargaan BAPPERIDA Kabupaten Pringsewu di tingkat nasional maupun Provinsi Lampung per tahun."
        />
    </Head>

    <PublicLayout title="Penghargaan">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Penghargaan</span>
                </nav>
            </div>
        </div>

        <!-- Soft Editorial Header (Motif Tapis Lampung) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-14">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col md:flex-row md:items-end justify-between gap-6">
                <div class="space-y-2.5 max-w-2xl">
                    <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                        Rekam Jejak Prestasi Daerah
                    </span>
                    <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] leading-tight">
                        Penghargaan BAPPERIDA Kabupaten Pringsewu
                    </h1>
                    <p class="text-sm sm:text-base text-slate-600 leading-relaxed">
                        Apresiasi tingkat nasional dan provinsi atas dedikasi perencanaan pembangunan, riset kebijakan, akuntabilitas kinerja, serta inovasi daerah Kabupaten Pringsewu.
                    </p>
                </div>

                <div class="flex items-center gap-3 shrink-0">
                    <div class="px-5 py-3 rounded-2xl bg-white border border-slate-200/90 shadow-2xs text-center">
                        <span class="block text-2xl font-extrabold text-[#024425] tabular-nums">{{ awards.length }}</span>
                        <span class="block text-[11px] font-semibold text-slate-500">Total Penghargaan</span>
                    </div>
                    <div class="px-5 py-3 rounded-2xl bg-white border border-slate-200/90 shadow-2xs text-center">
                        <span class="block text-2xl font-extrabold text-[#006c3a] tabular-nums">{{ availableYears.length }}</span>
                        <span class="block text-[11px] font-semibold text-slate-500">Rentang Tahun</span>
                    </div>
                </div>
            </div>
        </section>

        <!-- Main Content -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-8">
                <!-- Filter Bar (Tab Tahun + Kategori + Pencarian) -->
                <section class="bg-white rounded-2xl border border-slate-200/80 shadow-2xs p-4 sm:p-5 space-y-4">
                    <div class="flex flex-wrap items-center gap-2">
                        <button
                            type="button"
                            :class="[
                                selectedYear === 'Semua'
                                    ? 'bg-[#024425] text-white shadow-2xs'
                                    : 'bg-slate-50 hover:bg-emerald-50 text-slate-700',
                                'px-4 py-2 rounded-xl text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="selectedYear = 'Semua'"
                        >
                            Semua Tahun ({{ awards.length }})
                        </button>
                        <button
                            v-for="yr in availableYears"
                            :key="yr"
                            type="button"
                            :class="[
                                selectedYear === yr
                                    ? 'bg-[#024425] text-white shadow-2xs'
                                    : 'bg-slate-50 hover:bg-emerald-50 text-slate-700',
                                'px-4 py-2 rounded-xl text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="selectedYear = yr"
                        >
                            Tahun {{ yr }}
                        </button>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-12 gap-3 pt-3 border-t border-slate-100">
                        <div class="sm:col-span-7 relative">
                            <Search class="w-4 h-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Cari nama penghargaan, kategori, atau instansi pemberi..."
                                class="w-full pl-10 pr-3 py-2.5 rounded-xl border border-slate-200 bg-slate-50/70 focus:bg-white focus:border-[#006c3a] text-xs outline-none"
                            />
                        </div>
                        <div class="sm:col-span-5 flex items-center gap-2">
                            <select
                                v-model="selectedCategory"
                                class="flex-1 px-3.5 py-2.5 rounded-xl border border-slate-200 bg-slate-50/70 focus:bg-white focus:border-[#006c3a] text-xs font-semibold text-slate-700 outline-none"
                            >
                                <option v-for="cat in categories" :key="cat" :value="cat">
                                    {{ cat === 'Semua' ? 'Semua Kategori Penghargaan' : cat }}
                                </option>
                            </select>
                            <button
                                v-if="selectedYear !== 'Semua' || selectedCategory !== 'Semua' || searchQuery"
                                type="button"
                                class="px-3 py-2.5 rounded-xl border border-slate-200 bg-white hover:bg-slate-50 text-slate-600 text-xs font-bold cursor-pointer inline-flex items-center gap-1 shrink-0"
                                @click="resetFilters"
                            >
                                <RotateCcw class="w-3.5 h-3.5" />
                                <span>Reset</span>
                            </button>
                        </div>
                    </div>
                </section>

                <!-- Galeri Kartu Penghargaan Bergambar -->
                <section v-if="filteredAwards.length > 0" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                    <article
                        v-for="item in filteredAwards"
                        :key="item.id"
                        class="group bg-white rounded-2xl border border-slate-200/80 shadow-2xs hover:shadow-lg hover:border-[#006c3a]/40 transition-all overflow-hidden flex flex-col cursor-pointer"
                        @click="selectedAward = item"
                    >
                        <!-- Foto Penghargaan -->
                        <div class="relative aspect-[16/10] w-full bg-slate-100 overflow-hidden">
                            <img
                                v-if="item.image_path"
                                :src="item.image_path"
                                :alt="item.name"
                                loading="lazy"
                                class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                            />
                            <div v-else class="w-full h-full flex items-center justify-center bg-emerald-50 text-[#024425]">
                                <AwardIcon class="w-12 h-12 opacity-40" />
                            </div>
                            <div class="absolute inset-0 bg-gradient-to-t from-black/55 via-transparent to-transparent" />
                            <div class="absolute top-3 left-3 flex items-center gap-1.5">
                                <span class="px-2.5 py-1 rounded-lg bg-[#024425]/90 backdrop-blur-xs text-white text-[11px] font-extrabold">
                                    {{ item.year }}
                                </span>
                            </div>
                            <div class="absolute bottom-3 left-3 right-3">
                                <span class="inline-block px-2.5 py-0.5 rounded-md bg-white/90 backdrop-blur-xs text-[#024425] text-[10px] font-extrabold uppercase tracking-wider">
                                    {{ item.category }}
                                </span>
                            </div>
                        </div>

                        <!-- Konten Kartu -->
                        <div class="p-5 flex-1 flex flex-col justify-between space-y-4">
                            <div class="space-y-2">
                                <div class="flex items-center gap-2 text-[11px] font-semibold text-slate-500">
                                    <Calendar class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                    <span>{{ formatDateId(item.award_date) }}</span>
                                </div>

                                <h2 class="text-sm sm:text-base font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors leading-snug line-clamp-2">
                                    {{ item.name }}
                                </h2>

                                <p class="text-xs text-slate-600 leading-relaxed line-clamp-3">
                                    {{ item.description }}
                                </p>
                            </div>

                            <div class="pt-3 border-t border-slate-100 space-y-1 text-[11px] text-slate-500">
                                <div class="flex items-start gap-1.5 font-semibold text-slate-700">
                                    <Building2 class="w-3.5 h-3.5 text-[#006c3a] shrink-0 mt-0.5" />
                                    <span class="line-clamp-1">{{ item.organizer }}</span>
                                </div>
                                <div v-if="item.location" class="flex items-center gap-1.5 text-slate-500">
                                    <MapPin class="w-3.5 h-3.5 text-slate-400 shrink-0" />
                                    <span class="truncate">{{ item.location }}</span>
                                </div>
                            </div>
                        </div>
                    </article>
                </section>

                <div v-else class="bg-white rounded-2xl border border-slate-200/80 p-12 text-center space-y-3">
                    <AwardIcon class="w-10 h-10 text-slate-300 mx-auto" />
                    <h3 class="text-sm font-extrabold text-slate-800">Penghargaan Tidak Ditemukan</h3>
                    <p class="text-xs text-slate-500">Coba ubah filter tahun, kategori, atau kata kunci pencarian.</p>
                </div>
            </div>
        </main>

        <!-- MODAL DETAIL PENGHARGAAN (HEADER TAPIS + FOTO PENUH) -->
        <Teleport to="body">
            <div
                v-if="selectedAward"
                class="fixed inset-0 z-[100] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="selectedAward = null"
            >
                <div class="bg-white rounded-2xl border border-slate-200 shadow-2xl w-full max-w-3xl overflow-hidden flex flex-col max-h-[92vh]">
                    <div class="relative px-6 py-4 bg-[#024425] text-white overflow-hidden shrink-0">
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-30 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/92 via-[#024425]/75 to-[#024425]/45 pointer-events-none" />
                        <div class="relative z-10 flex items-start justify-between gap-4">
                            <div>
                                <span class="text-[10px] font-extrabold uppercase tracking-wider text-emerald-300">
                                    {{ selectedAward.category }} • Tahun {{ selectedAward.year }}
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold leading-snug mt-0.5">{{ selectedAward.name }}</h3>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-lg bg-black/30 hover:bg-black/50 text-white cursor-pointer shrink-0"
                                @click="selectedAward = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-6 overflow-y-auto space-y-5">
                        <div v-if="selectedAward.image_path" class="rounded-xl overflow-hidden border border-slate-200 bg-slate-100">
                            <img
                                :src="selectedAward.image_path"
                                :alt="selectedAward.name"
                                class="w-full max-h-80 object-cover"
                            />
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
                            <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Tanggal Diterima</span>
                                <strong class="text-slate-900">{{ formatDateId(selectedAward.award_date) }}</strong>
                            </div>
                            <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Instansi Pemberi</span>
                                <strong class="text-[#024425]">{{ selectedAward.organizer }}</strong>
                            </div>
                            <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Lokasi / Tempat</span>
                                <strong class="text-slate-900">{{ selectedAward.location || 'Kabupaten Pringsewu' }}</strong>
                            </div>
                        </div>

                        <p class="text-sm text-slate-700 leading-relaxed">
                            {{ selectedAward.description }}
                        </p>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end shrink-0">
                        <button
                            type="button"
                            class="px-5 py-2 rounded-xl bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="selectedAward = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

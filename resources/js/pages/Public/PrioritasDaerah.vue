<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    GraduationCap,
    Store,
    Building2,
    ShieldCheck,
    Leaf,
    Sparkles,
    Target,
    Users,
    FileText,
    BarChart3,
    Map as MapIcon,
    Newspaper,
    ArrowRight,
    Compass,
    X,
} from 'lucide-vue-next';

interface PriorityItem {
    id: string;
    kind: 'program' | 'strategi' | string;
    code: string;
    title: string;
    summary: string;
    details: string;
    image_path: string | null;
    icon_key: string;
    period_label: string;
    target_outcome: string | null;
    lead_opd: string | null;
    progress_percent: number;
    sort_order: number;
}

interface Props {
    items: PriorityItem[];
}

const props = defineProps<Props>();

const programs = computed(() => props.items.filter((i) => i.kind === 'program'));
const strategies = computed(() => props.items.filter((i) => i.kind === 'strategi'));
const activePeriod = computed(() => props.items[0]?.period_label || 'RPJMD 2025–2029');

const selectedProgram = ref<PriorityItem | null>(null);

onMounted(() => {
    if (typeof window === 'undefined') return;
    const itemId = new URLSearchParams(window.location.search).get('item')?.trim();
    if (itemId) {
        const found = props.items.find((i) => i.id === itemId);
        if (found) {
            selectedProgram.value = found;
        }
    }
});

const resolveIcon = (key: string) => {
    switch (key) {
        case 'graduation':
            return GraduationCap;
        case 'store':
            return Store;
        case 'shield':
            return ShieldCheck;
        case 'leaf':
            return Leaf;
        case 'sparkles':
            return Sparkles;
        default:
            return Building2;
    }
};
</script>

<template>
    <Head>
        <title>Prioritas Daerah - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Program prioritas unggulan dan strategi pembangunan Kabupaten Pringsewu sesuai arah kebijakan RPJMD Kabupaten Pringsewu."
        />
        <meta property="og:title" content="Prioritas Daerah - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Fokus program prioritas dan 4 pilar strategi pembangunan Kabupaten Pringsewu oleh BAPPERIDA."
        />
    </Head>

    <PublicLayout title="Prioritas Daerah">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">
                        Prioritas Daerah
                    </span>
                </nav>
            </div>
        </div>

        <!-- Editorial Header with Soft Tapis Background -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-14">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2.5 max-w-3xl">
                    <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                        <Compass class="w-3.5 h-3.5" />
                        <span>Arah Kebijakan {{ activePeriod }}</span>
                    </span>
                    <h1 class="text-2xl sm:text-3xl lg:text-4xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Prioritas Daerah Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Program prioritas unggulan dan strategi pembangunan jangka menengah Kabupaten Pringsewu yang disusun secara terpadu dan terukur dalam dokumen RPJMD Kabupaten Pringsewu.
                    </p>
                </div>

                <div class="flex flex-wrap items-center gap-2.5 shrink-0">
                    <Link
                        href="/capaian-pembangunan"
                        class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors shadow-xs"
                    >
                        <BarChart3 class="w-4 h-4" />
                        <span>Lihat Capaian Pembangunan</span>
                    </Link>
                    <Link
                        href="/gis"
                        class="inline-flex items-center gap-2 px-4 py-2.5 rounded-md bg-white hover:bg-emerald-50 border border-slate-300 text-[#024425] text-xs font-bold transition-colors"
                    >
                        <MapIcon class="w-4 h-4 text-[#006c3a]" />
                        <span>Peta Spasial GIS</span>
                    </Link>
                </div>
            </div>
        </section>

        <!-- MAIN CONTENT -->
        <div class="bg-[#F8FAFC] py-10 sm:py-12 space-y-14">
            <!-- SECTION 1: PROGRAM PRIORITAS + SIDEBAR -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 grid grid-cols-1 lg:grid-cols-12 gap-7 items-start">
                <!-- Left: Program Prioritas Cards (8 cols) -->
                <div class="lg:col-span-8 space-y-5">
                    <div class="border-b border-slate-200 pb-3.5">
                        <h2 class="text-lg sm:text-xl font-extrabold text-[#024425] tracking-tight">
                            Program Prioritas Pembangunan Daerah
                        </h2>
                        <p class="text-xs text-slate-500 mt-0.5">
                            Fokus intervensi strategis perangkat daerah untuk mempercepat kesejahteraan masyarakat Kabupaten Pringsewu.
                        </p>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-5">
                        <article
                            v-for="prog in programs"
                            :key="prog.id"
                            class="bg-white rounded-md border border-slate-200/90 hover:border-[#006c3a]/50 shadow-2xs hover:shadow-md transition-all duration-200 overflow-hidden flex flex-col justify-between group"
                        >
                            <div>
                                <!-- Visual Photo Header with Editorial Overlay -->
                                <div class="relative aspect-[16/9] bg-[#024425] overflow-hidden">
                                    <img
                                        :src="prog.image_path || '/images/hero/hero_welcome_arch.jpg'"
                                        :alt="prog.title"
                                        loading="lazy"
                                        class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-700 ease-out"
                                    />
                                    <div class="absolute inset-0 bg-gradient-to-t from-[#024425]/92 via-[#024425]/35 to-transparent" />

                                    <div class="absolute top-3.5 left-4 right-4 flex items-center justify-between gap-2">
                                        <span class="px-2.5 py-0.5 rounded-xs bg-[#024425]/90 backdrop-blur-xs text-emerald-200 border border-white/15 text-[10px] font-extrabold uppercase tracking-wider">
                                            {{ prog.code }} • {{ prog.period_label }}
                                        </span>
                                        <div class="w-8 h-8 rounded-sm bg-white/95 text-[#024425] flex items-center justify-center shadow-xs shrink-0">
                                            <component :is="resolveIcon(prog.icon_key)" class="w-4 h-4 text-[#006c3a]" />
                                        </div>
                                    </div>

                                    <div class="absolute bottom-3.5 left-4 right-4">
                                        <h3 class="text-sm sm:text-base font-extrabold text-white leading-snug drop-shadow-xs">
                                            {{ prog.title }}
                                        </h3>
                                    </div>
                                </div>

                                <!-- Body -->
                                <div class="p-5 space-y-4">
                                    <p class="text-xs sm:text-[13px] text-slate-600 leading-relaxed text-justify">
                                        {{ prog.summary }}
                                    </p>

                                    <div v-if="prog.target_outcome" class="p-3 rounded-sm bg-emerald-50/70 border border-emerald-200/70 space-y-0.5">
                                        <span class="flex items-center gap-1 text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                            <Target class="w-3 h-3" /> Target Kinerja Utama
                                        </span>
                                        <p class="text-xs font-bold text-[#024425]">
                                            {{ prog.target_outcome }}
                                        </p>
                                    </div>

                                    <!-- Realization Progress -->
                                    <div class="space-y-1.5">
                                        <div class="flex items-center justify-between text-[11px]">
                                            <span class="font-semibold text-slate-500">Progres Pelaksanaan</span>
                                            <span class="font-extrabold text-[#024425] tabular-nums">{{ prog.progress_percent }}%</span>
                                        </div>
                                        <div class="w-full h-1.5 rounded-full bg-slate-100 overflow-hidden">
                                            <div
                                                class="h-full rounded-full bg-gradient-to-r from-[#024425] to-[#006c3a]"
                                                :style="{ width: `${Math.min(100, Math.max(5, prog.progress_percent))}%` }"
                                            />
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div class="px-5 py-3.5 bg-slate-50/80 border-t border-slate-100 flex items-center justify-between gap-2">
                                <span v-if="prog.lead_opd" class="text-[11px] text-slate-500 truncate max-w-[65%]" :title="prog.lead_opd">
                                    {{ prog.lead_opd }}
                                </span>
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:text-[#006c3a] shrink-0 cursor-pointer"
                                    @click="selectedProgram = prog"
                                >
                                    <span>Selengkapnya</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </article>
                    </div>
                </div>

                <!-- Right: Integrated Quick Links Sidebar (4 cols) -->
                <aside class="lg:col-span-4 space-y-4 lg:sticky lg:top-24">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-3">
                        <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center">
                            <FileText class="w-4 h-4 text-[#006c3a]" />
                        </div>
                        <h3 class="text-sm font-extrabold text-[#024425]">
                            Dokumen RPJMD &amp; RKPD Pringsewu
                        </h3>
                        <p class="text-xs text-slate-600 leading-relaxed">
                            Pelajari arah kebijakan jangka menengah, pagu indikatif, dan matriks program resmi dalam dokumen perencanaan daerah.
                        </p>
                        <Link
                            href="/dokumen/perencanaan"
                            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors"
                        >
                            <span>Lihat Dokumen Perencanaan</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>

                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-3">
                        <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center">
                            <BarChart3 class="w-4 h-4 text-[#006c3a]" />
                        </div>
                        <h3 class="text-sm font-extrabold text-[#024425]">
                            Dashboard Capaian Pembangunan
                        </h3>
                        <p class="text-xs text-slate-600 leading-relaxed">
                            Pantau realisasi indikator makro (LPE, IPM, Kemiskinan, TPT) dan progres sektoral Kabupaten Pringsewu.
                        </p>
                        <Link
                            href="/capaian-pembangunan"
                            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm border border-slate-300 bg-white hover:bg-emerald-50 text-[#024425] text-xs font-bold transition-colors"
                        >
                            <span>Buka Dashboard Capaian</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>

                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-3">
                        <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center">
                            <Newspaper class="w-4 h-4 text-[#006c3a]" />
                        </div>
                        <h3 class="text-sm font-extrabold text-[#024425]">
                            Warta Perencanaan &amp; Evaluasi (PPE)
                        </h3>
                        <p class="text-xs text-slate-600 leading-relaxed">
                            Ikuti perkembangan forum Musrenbang, penyusunan RKPD, dan pengendalian program prioritas daerah.
                        </p>
                        <Link
                            href="/berita/ppe"
                            class="inline-flex items-center gap-1.5 text-xs font-bold text-[#006c3a] hover:text-[#024425] hover:underline"
                        >
                            <span>Baca Berita Bidang PPE</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>
                </aside>
            </section>

            <!-- SECTION 2: STRATEGI PEMBANGUNAN DAERAH (4 PILAR) -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 space-y-6">
                <div class="border-b border-slate-200 pb-4 flex flex-col sm:flex-row sm:items-end justify-between gap-2">
                    <div>
                        <span class="text-xs font-bold uppercase tracking-[0.14em] text-[#006c3a]">
                            Pilar Strategis {{ activePeriod }}
                        </span>
                        <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight mt-1">
                            Strategi Pembangunan Kabupaten Pringsewu
                        </h2>
                    </div>
                    <span class="text-xs font-semibold text-slate-500">
                        {{ strategies.length }} Pilar Strategi Utama
                    </span>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-5">
                    <article
                        v-for="(st, idx) in strategies"
                        :key="st.id"
                        class="bg-white rounded-md border border-slate-200/90 hover:border-[#006c3a]/50 p-5 shadow-2xs hover:shadow-md transition-all flex flex-col justify-between gap-4"
                    >
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="w-9 h-9 rounded-sm bg-[#024425] text-white font-extrabold text-sm flex items-center justify-center tabular-nums">
                                    {{ st.code || `0${idx + 1}` }}
                                </span>
                                <span v-if="st.target_outcome" class="text-[10px] font-bold px-2 py-0.5 rounded-xs bg-emerald-50 text-[#006c3a] border border-emerald-200/80">
                                    {{ st.target_outcome }}
                                </span>
                            </div>

                            <h3 class="text-sm font-extrabold text-slate-900 leading-snug">
                                {{ st.title }}
                            </h3>

                            <p class="text-xs text-slate-600 leading-relaxed text-justify">
                                {{ st.summary }}
                            </p>
                        </div>

                        <div class="pt-3 border-t border-slate-100 flex items-center justify-between text-[11px]">
                            <span class="font-semibold text-slate-400 truncate max-w-[70%]">
                                {{ st.lead_opd || 'BAPPERIDA Pringsewu' }}
                            </span>
                            <button
                                type="button"
                                class="font-bold text-[#024425] hover:text-[#006c3a] cursor-pointer"
                                @click="selectedProgram = st"
                            >
                                Detail →
                            </button>
                        </div>
                    </article>
                </div>
            </section>
        </div>

        <!-- DETAIL MODAL FOR PROGRAM / STRATEGI (Split Kiri Konten - Kanan Gambar + Header Tapis Gajah) -->
        <Teleport to="body">
            <div
                v-if="selectedProgram"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-4 sm:p-6"
                @click.self="selectedProgram = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-4xl max-h-[88vh] overflow-hidden flex flex-col">
                    <!-- Modal Header with Full-Bleed Soft Translucent Tapis Lampung + Tugu Gajah Background -->
                    <div
                        class="relative px-6 py-6 sm:px-7 sm:py-7 min-h-[126px] bg-[#024425] text-white shrink-0 overflow-hidden flex items-center"
                    >
                        <div
                            class="absolute inset-0 bg-cover bg-no-repeat opacity-55 pointer-events-none"
                            style="background-image: url('/images/backgrounds/modal_header_tapis_gajah.jpg'); background-position: center 38%;"
                            aria-hidden="true"
                        />
                        <div
                            class="absolute inset-0 bg-gradient-to-r from-[#024425]/80 via-[#024425]/45 to-[#024425]/25 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="relative z-10 w-full flex items-start justify-between gap-4">
                            <div class="space-y-1 max-w-xl">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/15 backdrop-blur-xs border border-white/15 text-[10px] font-extrabold uppercase tracking-wider text-emerald-200">
                                    {{ selectedProgram.kind === 'strategi' ? 'Strategi Pembangunan' : 'Program Prioritas' }} • {{ selectedProgram.code }}
                                </span>
                                <h3 class="text-base sm:text-xl font-extrabold leading-snug drop-shadow-xs">
                                    {{ selectedProgram.title }}
                                </h3>
                            </div>
                            <button
                                type="button"
                                aria-label="Tutup modal"
                                class="p-1.5 rounded-sm bg-black/25 hover:bg-black/45 border border-white/15 text-white cursor-pointer shrink-0 transition-colors"
                                @click="selectedProgram = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <!-- Scrollable Split Body: Kiri Konten, Kanan Gambar -->
                    <div class="p-6 sm:p-7 overflow-y-auto flex-1">
                        <div
                            :class="[
                                selectedProgram.image_path ? 'grid grid-cols-1 md:grid-cols-12 gap-6 items-start' : 'space-y-4',
                            ]"
                        >
                            <!-- Sisi Kiri: Konten Informasi -->
                            <div :class="[selectedProgram.image_path ? 'md:col-span-7' : '', 'space-y-4']">
                                <p class="text-xs sm:text-sm font-semibold text-slate-800 border-l-3 border-[#006c3a] pl-3.5 leading-relaxed text-justify">
                                    {{ selectedProgram.summary }}
                                </p>

                                <p class="text-xs sm:text-sm text-slate-600 leading-[1.85] text-justify whitespace-pre-line">
                                    {{ selectedProgram.details }}
                                </p>

                                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
                                    <div v-if="selectedProgram.target_outcome" class="p-3.5 rounded-sm bg-emerald-50/75 border border-emerald-200/80">
                                        <span class="flex items-center gap-1 text-[10px] font-extrabold uppercase text-[#006c3a]">
                                            <Target class="w-3 h-3" /> Target Kinerja
                                        </span>
                                        <span class="block text-xs font-bold text-[#024425] mt-1 leading-snug">
                                            {{ selectedProgram.target_outcome }}
                                        </span>
                                    </div>
                                    <div v-if="selectedProgram.lead_opd" class="p-3.5 rounded-sm bg-slate-50 border border-slate-200/80">
                                        <span class="flex items-center gap-1 text-[10px] font-extrabold uppercase text-slate-500">
                                            <Users class="w-3 h-3 text-[#006c3a]" /> Perangkat Daerah Pengampu
                                        </span>
                                        <span class="block text-xs font-bold text-slate-800 mt-1 leading-snug">
                                            {{ selectedProgram.lead_opd }}
                                        </span>
                                    </div>
                                </div>
                            </div>

                            <!-- Sisi Kanan: Gambar Ilustrasi + Progres -->
                            <div v-if="selectedProgram.image_path" class="md:col-span-5 space-y-3">
                                <div class="rounded-md overflow-hidden border border-slate-200 bg-slate-100 shadow-xs">
                                    <img
                                        :src="selectedProgram.image_path"
                                        :alt="selectedProgram.title"
                                        class="w-full aspect-[4/3] object-cover block"
                                    />
                                </div>

                                <div class="p-3.5 rounded-md bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between text-xs">
                                        <span class="font-bold text-slate-600">Progres Pelaksanaan</span>
                                        <span class="font-extrabold text-[#024425] tabular-nums">
                                            {{ selectedProgram.progress_percent }}%
                                        </span>
                                    </div>
                                    <div class="w-full h-2 rounded-full bg-slate-200 overflow-hidden">
                                        <div
                                            class="h-full rounded-full bg-gradient-to-r from-[#024425] to-[#006c3a]"
                                            :style="{ width: `${Math.min(100, Math.max(5, selectedProgram.progress_percent))}%` }"
                                        />
                                    </div>
                                    <span class="block text-[11px] text-slate-500">
                                        Periode Kebijakan: <strong class="text-slate-700">{{ selectedProgram.period_label }}</strong>
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Modal Footer -->
                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200/80 flex items-center justify-between gap-3 shrink-0">
                        <span class="text-[11px] font-semibold text-slate-400">
                            BAPPERIDA Kabupaten Pringsewu
                        </span>
                        <button
                            type="button"
                            class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer transition-colors"
                            @click="selectedProgram = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    Calendar,
    Clock,
    MapPin,
    Building2,
    ArrowRight,
    Search,
    CheckCircle2,
    Radio,
    CalendarClock,
    X,
} from 'lucide-vue-next';

interface AgendaItem {
    id: string;
    title: string;
    slug: string;
    category: string;
    organizer: string;
    location: string;
    maps_url: string | null;
    summary: string;
    description: string;
    start_at: string;
    end_at: string;
    status: 'ongoing' | 'upcoming' | 'completed' | string;
}

interface Props {
    agendas: AgendaItem[];
}

const props = defineProps<Props>();

const statusFilter = ref<'all' | 'ongoing' | 'upcoming' | 'completed'>('all');
const bidangFilter = ref('ALL');
const searchQuery = ref('');

const bidangOptions = ['ALL', 'UMUM', 'PPE', 'PPM', 'PSDA', 'IPW', 'RIDA'];

const counts = computed(() => {
    let ongoing = 0;
    let upcoming = 0;
    let completed = 0;
    for (const a of props.agendas) {
        if (a.status === 'ongoing') ongoing++;
        else if (a.status === 'upcoming') upcoming++;
        else completed++;
    }
    return {
        all: props.agendas.length,
        ongoing,
        upcoming,
        completed,
    };
});

const filteredAgendas = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.agendas.filter((a) => {
        const matchStatus = statusFilter.value === 'all' || a.status === statusFilter.value;
        const matchBidang = bidangFilter.value === 'ALL' || a.category.toUpperCase() === bidangFilter.value;
        const matchQuery =
            !q ||
            a.title.toLowerCase().includes(q) ||
            a.summary.toLowerCase().includes(q) ||
            a.location.toLowerCase().includes(q) ||
            a.organizer.toLowerCase().includes(q);
        return matchStatus && matchBidang && matchQuery;
    });
});

const formatFullDate = (iso: string): string => {
    try {
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            weekday: 'long',
            day: '2-digit',
            month: 'long',
            year: 'numeric',
        }).format(new Date(iso));
    } catch {
        return iso;
    }
};

const formatDateBlock = (startIso: string, endIso: string) => {
    try {
        const s = new Date(startIso);
        const e = new Date(endIso);
        const day = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', day: '2-digit' }).format(s);
        const month = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', month: 'short' }).format(s).toUpperCase();
        const year = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', year: 'numeric' }).format(s);
        const timeStart = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', hour: '2-digit', minute: '2-digit', hour12: false }).format(s);
        const timeEnd = new Intl.DateTimeFormat('id-ID', { timeZone: 'Asia/Jakarta', hour: '2-digit', minute: '2-digit', hour12: false }).format(e);
        return { day, month, year, timeRange: `${timeStart} – ${timeEnd} WIB` };
    } catch {
        return { day: '--', month: '---', year: '', timeRange: '' };
    }
};
</script>

<template>
    <Head>
        <title>Agenda Kegiatan & Timeline - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Linimasa (timeline) lengkap agenda kegiatan resmi BAPPERIDA Kabupaten Pringsewu yang sedang berlangsung, akan datang, maupun telah terlaksana."
        />
    </Head>

    <PublicLayout title="Agenda Kegiatan & Timeline">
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
                        Agenda Kegiatan & Timeline
                    </span>
                </nav>
            </div>
        </div>

        <!-- Soft Header Banner -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-12">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-6xl mx-auto px-4 sm:px-8 space-y-6">
                <div class="flex flex-col lg:flex-row lg:items-end justify-between gap-5">
                    <div class="space-y-2 max-w-2xl">
                        <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                            <Calendar class="w-3.5 h-3.5" />
                            <span>Linimasa Kegiatan Resmi</span>
                        </span>
                        <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight">
                            Timeline Agenda BAPPERIDA Kabupaten Pringsewu
                        </h1>
                        <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                            Pantau jadwal rapat koordinasi, forum perangkat daerah, FGD riset, dan kegiatan resmi yang sedang berjalan, akan datang, hingga arsip agenda yang telah terlaksana.
                        </p>
                    </div>

                    <!-- Summary Soft Counters -->
                    <div class="grid grid-cols-3 gap-2.5 shrink-0">
                        <div class="bg-white/95 rounded-md border border-emerald-200/80 px-3.5 py-2.5 text-center shadow-2xs">
                            <span class="block text-lg font-extrabold text-[#006c3a] tabular-nums">{{ counts.ongoing }}</span>
                            <span class="block text-[10px] font-bold text-slate-500 uppercase">Berjalan</span>
                        </div>
                        <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 text-center shadow-2xs">
                            <span class="block text-lg font-extrabold text-[#024425] tabular-nums">{{ counts.upcoming }}</span>
                            <span class="block text-[10px] font-bold text-slate-500 uppercase">Mendatang</span>
                        </div>
                        <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 text-center shadow-2xs">
                            <span class="block text-lg font-extrabold text-slate-600 tabular-nums">{{ counts.completed }}</span>
                            <span class="block text-[10px] font-bold text-slate-500 uppercase">Selesai</span>
                        </div>
                    </div>
                </div>

                <!-- Filter Bar (Status + Bidang + Search) -->
                <div class="bg-white/95 backdrop-blur-xs rounded-md border border-slate-200/90 p-3.5 sm:p-4 shadow-2xs space-y-3">
                    <div class="flex flex-col md:flex-row md:items-center justify-between gap-3">
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button
                                type="button"
                                :class="[
                                    statusFilter === 'all'
                                        ? 'bg-[#024425] text-white'
                                        : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                    'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer',
                                ]"
                                @click="statusFilter = 'all'"
                            >
                                Semua ({{ counts.all }})
                            </button>
                            <button
                                type="button"
                                :class="[
                                    statusFilter === 'ongoing'
                                        ? 'bg-[#006c3a] text-white'
                                        : 'bg-emerald-50 text-[#024425] hover:bg-emerald-100',
                                    'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer inline-flex items-center gap-1.5',
                                ]"
                                @click="statusFilter = 'ongoing'"
                            >
                                <Radio class="w-3.5 h-3.5" />
                                <span>Sedang Berjalan ({{ counts.ongoing }})</span>
                            </button>
                            <button
                                type="button"
                                :class="[
                                    statusFilter === 'upcoming'
                                        ? 'bg-[#024425] text-white'
                                        : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                    'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer inline-flex items-center gap-1.5',
                                ]"
                                @click="statusFilter = 'upcoming'"
                            >
                                <CalendarClock class="w-3.5 h-3.5" />
                                <span>Akan Datang ({{ counts.upcoming }})</span>
                            </button>
                            <button
                                type="button"
                                :class="[
                                    statusFilter === 'completed'
                                        ? 'bg-slate-700 text-white'
                                        : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                    'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer inline-flex items-center gap-1.5',
                                ]"
                                @click="statusFilter = 'completed'"
                            >
                                <CheckCircle2 class="w-3.5 h-3.5" />
                                <span>Selesai ({{ counts.completed }})</span>
                            </button>
                        </div>

                        <div class="relative w-full md:w-72">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Cari judul, lokasi, atau bidang..."
                                class="w-full pl-9 pr-8 py-1.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                            <button
                                v-if="searchQuery"
                                type="button"
                                class="absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-700 cursor-pointer"
                                @click="searchQuery = ''"
                            >
                                <X class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </div>

                    <div class="flex items-center gap-1.5 overflow-x-auto pt-2 border-t border-slate-100 text-[11px]">
                        <span class="text-slate-400 font-semibold mr-1 shrink-0">Bidang:</span>
                        <button
                            v-for="b in bidangOptions"
                            :key="b"
                            type="button"
                            :class="[
                                bidangFilter === b
                                    ? 'bg-emerald-50 text-[#024425] border-[#006c3a]/40 font-extrabold'
                                    : 'bg-white text-slate-600 border-slate-200 hover:border-slate-300 font-semibold',
                                'px-2.5 py-1 rounded-xs border transition-colors cursor-pointer shrink-0',
                            ]"
                            @click="bidangFilter = b"
                        >
                            {{ b === 'ALL' ? 'Semua Bidang' : b }}
                        </button>
                    </div>
                </div>
            </div>
        </section>

        <!-- Soft Modern Vertical Timeline Section -->
        <section class="bg-[#F8FAFC] py-10 sm:py-14">
            <div class="max-w-5xl mx-auto px-4 sm:px-8">
                <!-- Empty State -->
                <div
                    v-if="filteredAgendas.length === 0"
                    class="bg-white rounded-md border border-slate-200/90 p-12 text-center space-y-3"
                >
                    <Calendar class="w-10 h-10 text-slate-300 mx-auto" />
                    <h2 class="text-base font-bold text-slate-800">Tidak Ada Agenda yang Sesuai</h2>
                    <p class="text-xs text-slate-500">
                        Coba ubah filter status, bidang, atau kata kunci pencarian Anda.
                    </p>
                    <button
                        type="button"
                        class="px-4 py-2 rounded-sm bg-[#024425] text-white text-xs font-bold cursor-pointer"
                        @click="
                            statusFilter = 'all';
                            bidangFilter = 'ALL';
                            searchQuery = '';
                        "
                    >
                        Tampilkan Semua Agenda
                    </button>
                </div>

                <!-- Vertical Timeline -->
                <div v-else class="relative pl-7 sm:pl-12 space-y-6">
                    <!-- Continuous Soft Vertical Spine -->
                    <div
                        class="absolute left-[11px] sm:left-[19px] top-3 bottom-3 w-[2px] bg-gradient-to-b from-[#006c3a]/60 via-emerald-700/20 to-slate-200 rounded-full"
                        aria-hidden="true"
                    />

                    <article
                        v-for="item in filteredAgendas"
                        :key="item.id"
                        class="relative group"
                    >
                        <!-- Timeline Status Node -->
                        <div
                            :class="[
                                item.status === 'ongoing'
                                    ? 'bg-[#006c3a] ring-4 ring-emerald-200/80'
                                    : item.status === 'upcoming'
                                      ? 'bg-[#024425] ring-4 ring-emerald-100/70'
                                      : 'bg-slate-300 ring-4 ring-slate-100',
                                'absolute -left-[25px] sm:-left-[37px] top-6 w-4 h-4 rounded-full border-2 border-white shadow-xs transition-transform group-hover:scale-110',
                            ]"
                            aria-hidden="true"
                        />

                        <!-- Timeline Soft Card -->
                        <div
                            :class="[
                                item.status === 'completed'
                                    ? 'bg-white/85 border-slate-200/80 hover:bg-white'
                                    : 'bg-white border-slate-200/90 hover:border-[#006c3a]/45',
                                'rounded-md border shadow-2xs hover:shadow-md transition-all duration-200 overflow-hidden',
                            ]"
                        >
                            <!-- Soft Top Date Strip -->
                            <div
                                :class="[
                                    item.status === 'ongoing'
                                        ? 'bg-emerald-50/75 border-emerald-100'
                                        : item.status === 'upcoming'
                                          ? 'bg-slate-50/90 border-slate-100'
                                          : 'bg-slate-50/50 border-slate-100',
                                    'px-5 py-2.5 border-b flex flex-wrap items-center justify-between gap-2 text-xs',
                                ]"
                            >
                                <div class="flex flex-wrap items-center gap-2">
                                    <span
                                        v-if="item.status === 'ongoing'"
                                        class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-xs bg-[#006c3a] text-white text-[10px] font-extrabold uppercase tracking-wide"
                                    >
                                        <span class="w-1.5 h-1.5 rounded-full bg-emerald-200 animate-pulse" />
                                        <span>Sedang Berjalan</span>
                                    </span>
                                    <span
                                        v-else-if="item.status === 'upcoming'"
                                        class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-xs bg-[#024425]/10 text-[#024425] text-[10px] font-extrabold uppercase tracking-wide"
                                    >
                                        <span>Akan Datang</span>
                                    </span>
                                    <span
                                        v-else
                                        class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-xs bg-slate-200/80 text-slate-600 text-[10px] font-bold uppercase tracking-wide"
                                    >
                                        <CheckCircle2 class="w-3 h-3" />
                                        <span>Terlaksana</span>
                                    </span>

                                    <span class="font-bold text-slate-700">
                                        {{ formatFullDate(item.start_at) }}
                                    </span>
                                </div>

                                <span class="inline-flex items-center gap-1.5 text-[11px] font-semibold text-slate-500">
                                    <Clock class="w-3.5 h-3.5 text-[#006c3a]" />
                                    {{ formatDateBlock(item.start_at, item.end_at).timeRange }}
                                </span>
                            </div>

                            <!-- Card Body -->
                            <div class="p-5 sm:p-6 flex flex-col md:flex-row md:items-start justify-between gap-4">
                                <div class="space-y-2.5 min-w-0 flex-1">
                                    <div class="flex items-center gap-2">
                                        <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold uppercase tracking-wider">
                                            {{ item.category }}
                                        </span>
                                        <span class="text-[11px] font-semibold text-slate-500 truncate">
                                            {{ item.organizer }}
                                        </span>
                                    </div>

                                    <h2
                                        :class="[
                                            item.status === 'completed' ? 'text-slate-700' : 'text-slate-900',
                                            'text-base sm:text-lg font-extrabold group-hover:text-[#024425] leading-snug transition-colors',
                                        ]"
                                    >
                                        <Link :href="`/agenda/${item.slug}`">
                                            {{ item.title }}
                                        </Link>
                                    </h2>

                                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed text-justify">
                                        {{ item.summary }}
                                    </p>

                                    <div class="pt-1 flex flex-wrap items-center gap-x-4 gap-y-1.5 text-xs text-slate-500">
                                        <span class="inline-flex items-center gap-1.5">
                                            <MapPin class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                            <span>{{ item.location }}</span>
                                        </span>
                                        <span class="inline-flex items-center gap-1.5">
                                            <Building2 class="w-3.5 h-3.5 text-slate-400 shrink-0" />
                                            <span>{{ item.organizer }}</span>
                                        </span>
                                    </div>
                                </div>

                                <div class="shrink-0 self-start md:self-center pt-1 md:pt-0">
                                    <Link
                                        :href="`/agenda/${item.slug}`"
                                        class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors shadow-2xs"
                                    >
                                        <span>Detail Lengkap</span>
                                        <ArrowRight class="w-3.5 h-3.5" />
                                    </Link>
                                </div>
                            </div>
                        </div>
                    </article>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { notify } from '@/lib/toast';
import {
    Home,
    ChevronRight,
    Calendar,
    Clock,
    MapPin,
    Building2,
    ArrowLeft,
    ArrowRight,
    CheckCircle2,
    ExternalLink,
    Share2,
    Link2,
    Check,
    Quote,
} from 'lucide-vue-next';

interface AgendaDetail {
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
    agenda: AgendaDetail;
    otherAgendas: AgendaDetail[];
}

const props = defineProps<Props>();

const currentUrl = ref('');
const copied = ref(false);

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

const formatTimeRange = (startIso: string, endIso: string): string => {
    try {
        const s = new Date(startIso);
        const e = new Date(endIso);
        const t1 = new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            hour: '2-digit',
            minute: '2-digit',
            hour12: false,
        }).format(s);
        const t2 = new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            hour: '2-digit',
            minute: '2-digit',
            hour12: false,
        }).format(e);
        return `${t1} – ${t2} WIB`;
    } catch {
        return '';
    }
};

interface ContentBlock {
    type: 'paragraph' | 'quote';
    text: string;
    attribution?: string;
}

const contentBlocks = computed<ContentBlock[]>(() => {
    const raw = (props.agenda.description || '').trim();
    if (!raw) return [];
    return raw
        .split(/\n{2,}/)
        .map((s) => s.trim())
        .filter(Boolean)
        .map((line) => {
            if (line.startsWith('>')) {
                const cleaned = line.replace(/^>+\s*/, '').trim();
                const parts = cleaned.split(/\s+—\s+|\s+--\s+/);
                return {
                    type: 'quote',
                    text: parts[0].replace(/^[""“”]|[""“”]$/g, '').trim(),
                    attribution: parts[1]?.trim(),
                };
            }
            return { type: 'paragraph', text: line };
        });
});

const shareLinks = computed(() => {
    const url = encodeURIComponent(currentUrl.value);
    const text = encodeURIComponent(`Agenda BAPPERIDA Pringsewu: ${props.agenda.title}`);
    return {
        whatsapp: `https://wa.me/?text=${text}%20${url}`,
        telegram: `https://t.me/share/url?url=${url}&text=${text}`,
    };
});

const copyLink = async () => {
    try {
        await navigator.clipboard.writeText(currentUrl.value || window.location.href);
        copied.value = true;
        notify.success('Tautan Agenda Disalin', 'Tautan jadwal kegiatan berhasil disalin ke papan klip.');
        setTimeout(() => {
            copied.value = false;
        }, 2500);
    } catch {
        notify.error('Gagal Menyalin', 'Salin tautan langsung dari address bar browser.');
    }
};

onMounted(() => {
    currentUrl.value = window.location.href;
});
</script>

<template>
    <Head>
        <title>{{ agenda.title }} - Agenda BAPPERIDA Kabupaten Pringsewu</title>
        <meta name="description" :content="agenda.summary" />
        <meta property="og:title" :content="`${agenda.title} - BAPPERIDA Kabupaten Pringsewu`" />
        <meta property="og:description" :content="agenda.summary" />
    </Head>

    <PublicLayout :title="agenda.title">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <Link href="/agenda" class="hover:text-[#024425] font-medium transition-colors">
                        Agenda Kegiatan
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425] line-clamp-1 max-w-xs sm:max-w-md" aria-current="page">
                        {{ agenda.title }}
                    </span>
                </nav>
            </div>
        </div>

        <!-- Main Detail Layout -->
        <div class="bg-[#F8FAFC] py-8 sm:py-12">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                <!-- LEFT: FULL AGENDA DETAIL (8 cols) -->
                <div class="lg:col-span-8 space-y-6">
                    <article class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <!-- Top Accent Header -->
                        <header class="p-6 sm:p-8 border-b border-slate-100 space-y-4">
                            <div class="flex flex-wrap items-center gap-2">
                                <span
                                    v-if="agenda.status === 'ongoing'"
                                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-xs bg-[#006c3a] text-white text-[11px] font-extrabold uppercase tracking-wide"
                                >
                                    <span class="w-1.5 h-1.5 rounded-full bg-emerald-200 animate-pulse" />
                                    <span>Sedang Berjalan</span>
                                </span>
                                <span
                                    v-else-if="agenda.status === 'upcoming'"
                                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[11px] font-extrabold uppercase tracking-wide"
                                >
                                    <span>Akan Datang</span>
                                </span>
                                <span
                                    v-else
                                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xs bg-slate-100 text-slate-600 border border-slate-200 text-[11px] font-bold uppercase tracking-wide"
                                >
                                    <CheckCircle2 class="w-3.5 h-3.5" />
                                    <span>Telah Terlaksana</span>
                                </span>

                                <span class="px-2.5 py-1 rounded-xs bg-[#024425] text-white text-[11px] font-extrabold uppercase tracking-wider">
                                    Bidang {{ agenda.category }}
                                </span>
                            </div>

                            <h1 class="text-2xl sm:text-3xl font-extrabold text-slate-900 tracking-tight leading-snug">
                                {{ agenda.title }}
                            </h1>

                            <p class="text-sm sm:text-base text-slate-600 leading-relaxed font-medium border-l-3 border-[#006c3a] pl-4">
                                {{ agenda.summary }}
                            </p>
                        </header>

                        <!-- Structured Schedule & Location Info Grid -->
                        <div class="p-6 sm:px-8 bg-[#F8FAFC]/80 border-b border-slate-100 grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div class="bg-white rounded-md border border-slate-200/80 p-4 flex items-start gap-3">
                                <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center shrink-0">
                                    <Calendar class="w-4 h-4 text-[#006c3a]" />
                                </div>
                                <div class="min-w-0">
                                    <span class="block text-[10px] font-bold uppercase tracking-wider text-slate-400">
                                        Tanggal Pelaksanaan
                                    </span>
                                    <span class="block text-xs sm:text-sm font-bold text-slate-900 mt-0.5">
                                        {{ formatFullDate(agenda.start_at) }}
                                    </span>
                                </div>
                            </div>

                            <div class="bg-white rounded-md border border-slate-200/80 p-4 flex items-start gap-3">
                                <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center shrink-0">
                                    <Clock class="w-4 h-4 text-[#006c3a]" />
                                </div>
                                <div class="min-w-0">
                                    <span class="block text-[10px] font-bold uppercase tracking-wider text-slate-400">
                                        Waktu Kegiatan
                                    </span>
                                    <span class="block text-xs sm:text-sm font-bold text-slate-900 mt-0.5">
                                        {{ formatTimeRange(agenda.start_at, agenda.end_at) }}
                                    </span>
                                </div>
                            </div>

                            <div class="bg-white rounded-md border border-slate-200/80 p-4 flex items-start gap-3">
                                <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center shrink-0">
                                    <MapPin class="w-4 h-4 text-[#006c3a]" />
                                </div>
                                <div class="min-w-0 flex-1">
                                    <span class="block text-[10px] font-bold uppercase tracking-wider text-slate-400">
                                        Lokasi / Tempat
                                    </span>
                                    <span class="block text-xs sm:text-sm font-bold text-slate-900 mt-0.5">
                                        {{ agenda.location }}
                                    </span>
                                    <a
                                        v-if="agenda.maps_url"
                                        :href="agenda.maps_url"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1 text-[11px] font-bold text-[#006c3a] hover:text-[#024425] hover:underline mt-1.5"
                                    >
                                        <span>Buka Petunjuk Arah (Google Maps)</span>
                                        <ExternalLink class="w-3 h-3" />
                                    </a>
                                </div>
                            </div>

                            <div class="bg-white rounded-md border border-slate-200/80 p-4 flex items-start gap-3">
                                <div class="w-9 h-9 rounded-sm bg-emerald-50 text-[#024425] flex items-center justify-center shrink-0">
                                    <Building2 class="w-4 h-4 text-[#006c3a]" />
                                </div>
                                <div class="min-w-0">
                                    <span class="block text-[10px] font-bold uppercase tracking-wider text-slate-400">
                                        Penyelenggara / Unit Kerja
                                    </span>
                                    <span class="block text-xs sm:text-sm font-bold text-slate-900 mt-0.5">
                                        {{ agenda.organizer }}
                                    </span>
                                </div>
                            </div>
                        </div>

                        <!-- Full Description Body (Justified + Blockquote Support) -->
                        <div class="p-6 sm:p-8 space-y-5 text-sm sm:text-[15px] text-slate-700 leading-[1.85]">
                            <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Uraian & Informasi Lengkap Kegiatan
                            </h2>

                            <template v-for="(block, idx) in contentBlocks" :key="idx">
                                <blockquote
                                    v-if="block.type === 'quote'"
                                    class="my-6 bg-emerald-50/60 border-l-4 border-[#024425] rounded-r-md px-5 py-4 space-y-2"
                                >
                                    <Quote class="w-4 h-4 text-[#006c3a]" />
                                    <p class="text-sm sm:text-base font-semibold italic text-slate-800 leading-relaxed text-justify">
                                        “{{ block.text }}”
                                    </p>
                                    <footer v-if="block.attribution" class="text-xs font-bold text-[#024425]">
                                        — {{ block.attribution }}
                                    </footer>
                                </blockquote>

                                <p v-else class="text-justify">
                                    {{ block.text }}
                                </p>
                            </template>
                        </div>

                        <!-- Footer Share & Back Bar -->
                        <div class="px-6 sm:px-8 py-4 bg-slate-50/80 border-t border-slate-100 flex flex-wrap items-center justify-between gap-3">
                            <Link
                                href="/agenda"
                                class="inline-flex items-center gap-1.5 text-xs font-bold text-[#024425] hover:text-[#006c3a]"
                            >
                                <ArrowLeft class="w-3.5 h-3.5" />
                                <span>Kembali ke Timeline Agenda</span>
                            </Link>

                            <div class="flex flex-wrap items-center gap-2">
                                <span class="inline-flex items-center gap-1 text-[11px] font-bold text-slate-500">
                                    <Share2 class="w-3.5 h-3.5 text-[#006c3a]" />
                                    Bagikan:
                                </span>
                                <a
                                    :href="shareLinks.whatsapp"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="px-2.5 py-1.5 rounded-sm bg-[#25D366]/10 hover:bg-[#25D366] text-[#128C7E] hover:text-white text-[11px] font-bold transition-colors"
                                >
                                    WhatsApp
                                </a>
                                <a
                                    :href="shareLinks.telegram"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="px-2.5 py-1.5 rounded-sm bg-sky-50 hover:bg-sky-600 text-sky-700 hover:text-white text-[11px] font-bold transition-colors"
                                >
                                    Telegram
                                </a>
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-sm border border-slate-300 bg-white hover:bg-emerald-50 hover:border-[#006c3a] text-slate-700 hover:text-[#024425] text-[11px] font-bold transition-colors cursor-pointer"
                                    @click="copyLink"
                                >
                                    <Check v-if="copied" class="w-3.5 h-3.5 text-[#006c3a]" />
                                    <Link2 v-else class="w-3.5 h-3.5" />
                                    <span>{{ copied ? 'Tersalin' : 'Salin Link' }}</span>
                                </button>
                            </div>
                        </div>
                    </article>
                </div>

                <!-- RIGHT SIDEBAR: OTHER AGENDAS (4 cols) -->
                <aside class="lg:col-span-4 space-y-6 lg:sticky lg:top-24">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between">
                            <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Agenda Kegiatan Lainnya
                            </h2>
                            <Link href="/agenda" class="text-[11px] font-bold text-[#006c3a] hover:underline">
                                Semua
                            </Link>
                        </div>

                        <ul class="divide-y divide-slate-100">
                            <li
                                v-for="other in otherAgendas"
                                :key="other.id"
                                class="p-4 hover:bg-emerald-50/40 transition-colors group"
                            >
                                <div class="space-y-1.5">
                                    <div class="flex items-center justify-between gap-2 text-[10px]">
                                        <span class="font-extrabold text-[#006c3a] uppercase">
                                            {{ other.category }}
                                        </span>
                                        <span
                                            :class="[
                                                other.status === 'ongoing'
                                                    ? 'text-[#006c3a] font-extrabold'
                                                    : other.status === 'upcoming'
                                                      ? 'text-[#024425] font-bold'
                                                      : 'text-slate-400 font-semibold',
                                            ]"
                                        >
                                            {{
                                                other.status === 'ongoing'
                                                    ? 'Sedang Berjalan'
                                                    : other.status === 'upcoming'
                                                      ? 'Akan Datang'
                                                      : 'Terlaksana'
                                            }}
                                        </span>
                                    </div>
                                    <h3 class="text-xs font-bold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                        <Link :href="`/agenda/${other.slug}`">
                                            {{ other.title }}
                                        </Link>
                                    </h3>
                                    <p class="text-[11px] text-slate-400">
                                        {{ formatFullDate(other.start_at) }}
                                    </p>
                                </div>
                            </li>
                        </ul>

                        <div class="p-4 bg-slate-50/80 border-t border-slate-100">
                            <Link
                                href="/agenda"
                                class="w-full inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors"
                            >
                                <span>Lihat Timeline Lengkap</span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                        </div>
                    </div>
                </aside>
            </div>
        </div>
    </PublicLayout>
</template>

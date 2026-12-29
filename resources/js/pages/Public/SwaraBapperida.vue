<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    Headphones,
    Play,
    Pause,
    SkipBack,
    SkipForward,
    RotateCcw,
    RotateCw,
    Volume2,
    VolumeX,
    Video,
    Search,
    Clock,
    Disc3,
    Radio,
    ExternalLink,
    Calendar,
} from 'lucide-vue-next';

interface PodcastItem {
    id: string;
    media_type: 'audio' | 'video' | string;
    episode_number: number;
    title: string;
    host_or_guest: string;
    category: string;
    duration_label: string;
    description: string;
    cover_image: string | null;
    audio_path: string | null;
    youtube_url: string | null;
    published_date: string;
    play_count: number;
    is_featured: boolean;
}

interface Props {
    episodes: PodcastItem[];
}

const props = defineProps<Props>();

const activeTab = ref<'audio' | 'video'>('audio');
const searchQuery = ref('');
const activeCategory = ref<string>('all');

const audioEpisodes = computed(() => props.episodes.filter((e) => e.media_type === 'audio'));
const videoEpisodes = computed(() => props.episodes.filter((e) => e.media_type === 'video'));

const categories = computed(() => {
    const set = new Set<string>();
    for (const e of audioEpisodes.value) {
        if (e.category) set.add(e.category);
    }
    return Array.from(set);
});

const filteredAudio = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return audioEpisodes.value.filter((e) => {
        const matchCat = activeCategory.value === 'all' || e.category === activeCategory.value;
        const matchQ =
            !q ||
            e.title.toLowerCase().includes(q) ||
            e.host_or_guest.toLowerCase().includes(q) ||
            e.description.toLowerCase().includes(q);
        return matchCat && matchQ;
    });
});

// --- SPOTIFY-STYLE HTML5 AUDIO ENGINE ---
const currentAudioIndex = ref(0);
const currentAudio = computed<PodcastItem | null>(
    () => audioEpisodes.value[currentAudioIndex.value] ?? audioEpisodes.value[0] ?? null
);

const audioEl = ref<HTMLAudioElement | null>(null);
const isPlaying = ref(false);
const currentTime = ref(0);
const duration = ref(0);
const volume = ref(0.85);
const isMuted = ref(false);
const playbackRate = ref(1);
const speedSteps = [1, 1.25, 1.5, 2];

const progressPercent = computed(() => {
    if (!duration.value || duration.value <= 0) return 0;
    return Math.min(100, (currentTime.value / duration.value) * 100);
});

const formatSec = (sec: number) => {
    if (!Number.isFinite(sec) || sec < 0) return '00:00';
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
};

const togglePlay = async () => {
    if (!audioEl.value || !currentAudio.value?.audio_path) return;
    if (isPlaying.value) {
        audioEl.value.pause();
    } else {
        try {
            await audioEl.value.play();
        } catch {
            // Browser autoplay policy fallback
        }
    }
};

const selectAndPlayEpisode = async (ep: PodcastItem) => {
    const idx = audioEpisodes.value.findIndex((e) => e.id === ep.id);
    if (idx < 0) return;

    if (idx === currentAudioIndex.value && audioEl.value) {
        togglePlay();
        return;
    }

    currentAudioIndex.value = idx;
    currentTime.value = 0;
    setTimeout(async () => {
        if (!audioEl.value) return;
        audioEl.value.load();
        audioEl.value.playbackRate = playbackRate.value;
        try {
            await audioEl.value.play();
        } catch {
            // ignore
        }
    }, 40);
};

const playPrev = () => {
    if (audioEpisodes.value.length === 0) return;
    const prevIdx =
        currentAudioIndex.value > 0 ? currentAudioIndex.value - 1 : audioEpisodes.value.length - 1;
    selectAndPlayEpisode(audioEpisodes.value[prevIdx]);
};

const playNext = () => {
    if (audioEpisodes.value.length === 0) return;
    const nextIdx = (currentAudioIndex.value + 1) % audioEpisodes.value.length;
    selectAndPlayEpisode(audioEpisodes.value[nextIdx]);
};

const seekBy = (delta: number) => {
    if (!audioEl.value) return;
    const next = Math.max(0, Math.min(duration.value || 0, audioEl.value.currentTime + delta));
    audioEl.value.currentTime = next;
    currentTime.value = next;
};

const onScrub = (e: Event) => {
    if (!audioEl.value) return;
    const val = Number((e.target as HTMLInputElement).value);
    audioEl.value.currentTime = val;
    currentTime.value = val;
};

const cycleSpeed = () => {
    const nextIdx = (speedSteps.indexOf(playbackRate.value) + 1) % speedSteps.length;
    playbackRate.value = speedSteps[nextIdx];
    if (audioEl.value) audioEl.value.playbackRate = playbackRate.value;
};

const toggleMute = () => {
    isMuted.value = !isMuted.value;
    if (audioEl.value) audioEl.value.muted = isMuted.value;
};

const onVolumeChange = (e: Event) => {
    const v = Number((e.target as HTMLInputElement).value);
    volume.value = v;
    isMuted.value = v === 0;
    if (audioEl.value) {
        audioEl.value.volume = v;
        audioEl.value.muted = isMuted.value;
    }
};

// --- VIDEO PODCAST ---
const activeVideoIndex = ref(0);

onMounted(() => {
    if (typeof window === 'undefined') return;
    const params = new URLSearchParams(window.location.search);
    const tab = params.get('tab')?.trim();
    const epId = params.get('episode')?.trim();

    if (tab === 'video' || tab === 'audio') {
        activeTab.value = tab;
    }

    if (epId) {
        const aIdx = audioEpisodes.value.findIndex((e) => e.id === epId);
        if (aIdx >= 0) {
            activeTab.value = 'audio';
            currentAudioIndex.value = aIdx;
            return;
        }
        const vIdx = videoEpisodes.value.findIndex((e) => e.id === epId);
        if (vIdx >= 0) {
            activeTab.value = 'video';
            activeVideoIndex.value = vIdx;
        }
    }
});
const currentVideo = computed<PodcastItem | null>(
    () => videoEpisodes.value[activeVideoIndex.value] ?? videoEpisodes.value[0] ?? null
);

const toYoutubeEmbed = (raw?: string | null): string | null => {
    if (!raw) return null;
    try {
        const u = new URL(raw.startsWith('http') ? raw : `https://${raw}`);
        const host = u.hostname.toLowerCase().replace(/^www\./, '');
        let id = '';
        if (host === 'youtu.be') {
            id = u.pathname.split('/').filter(Boolean)[0] ?? '';
        } else if (u.pathname.startsWith('/embed/')) {
            id = u.pathname.split('/').filter(Boolean)[1] ?? '';
        } else if (u.pathname.startsWith('/shorts/')) {
            id = u.pathname.split('/').filter(Boolean)[1] ?? '';
        } else {
            id = u.searchParams.get('v') ?? '';
        }
        return /^[a-zA-Z0-9_-]{6,20}$/.test(id) ? `https://www.youtube.com/embed/${id}` : null;
    } catch {
        return null;
    }
};

watch(activeTab, (tab) => {
    // Jika user pindah ke Video Podcast saat audio sedang diputar, biarkan kontrol tetap mudah di mini-bar
    if (tab === 'video' && isPlaying.value && audioEl.value) {
        audioEl.value.pause();
    }
});

onUnmounted(() => {
    if (audioEl.value) {
        audioEl.value.pause();
    }
});
</script>

<template>
    <Head>
        <title>SWARA BAPPERIDA - Audio &amp; Video Podcast Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Dengarkan audio podcast dan tonton video podcast resmi SWARA BAPPERIDA Kabupaten Pringsewu: obrolan perencanaan pembangunan, inovasi daerah, stunting, dan potensi Pringsewu."
        />
        <meta property="og:title" content="SWARA BAPPERIDA - Audio & Video Podcast Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Platform audio & video podcast resmi BAPPERIDA Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="SWARA BAPPERIDA">
        <!-- Hidden Native HTML5 Audio Element -->
        <audio
            ref="audioEl"
            :src="currentAudio?.audio_path || undefined"
            preload="metadata"
            @play="isPlaying = true"
            @pause="isPlaying = false"
            @ended="playNext"
            @timeupdate="currentTime = audioEl?.currentTime || 0"
            @loadedmetadata="duration = audioEl?.duration || 0"
        />

        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">SWARA BAPPERIDA (Podcast)</span>
                </nav>
            </div>
        </div>

        <!-- SPOTIFY-STYLE STUDIO HERO STAGE (Soft Light Putih + Background Tapis) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] text-slate-900 py-8 sm:py-11 border-b border-slate-200/80">
            <!-- Soft Tapis Lampung Background -->
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />

            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-6">
                <!-- Top Brand Row -->
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div class="flex items-center gap-3">
                        <span class="w-10 h-10 rounded-sm bg-emerald-50 border border-emerald-200 flex items-center justify-center text-[#024425] shrink-0">
                            <Radio class="w-5 h-5 text-[#006c3a]" />
                        </span>
                        <div>
                            <span class="block text-[10px] font-extrabold uppercase tracking-[0.2em] text-[#006c3a]">
                                Official Audio &amp; Video Podcast
                            </span>
                            <h1 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight leading-tight">
                                SWARA BAPPERIDA Kabupaten Pringsewu
                            </h1>
                        </div>
                    </div>

                    <a
                        href="https://www.youtube.com/@swarabapperida"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-sm bg-[#FF0000] hover:bg-[#CC0000] text-xs font-bold text-white shadow-xs self-start sm:self-auto transition-colors"
                    >
                        <!-- Official YouTube Icon -->
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            viewBox="0 0 24 24"
                            class="w-4 h-4 shrink-0 fill-current"
                            aria-hidden="true"
                        >
                            <path d="M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814ZM9.545 15.568V8.432L15.818 12l-6.273 3.568Z" />
                        </svg>
                        <span>Channel YouTube @swarabapperida</span>
                        <ExternalLink class="w-3.5 h-3.5 opacity-90 shrink-0" />
                    </a>
                </div>

                <!-- NOW PLAYING SPOTIFY PLAYER STAGE -->
                <div
                    v-if="currentAudio"
                    class="rounded-md bg-gradient-to-br from-[#061810] via-[#024425] to-[#0a2a1b] text-white border border-emerald-900/40 p-5 sm:p-7 shadow-xl grid grid-cols-1 lg:grid-cols-12 gap-7 items-center"
                >
                    <!-- LEFT: ALBUM COVER + SPINNING VINYL + ANIMATED CASSETTE REEL -->
                    <div class="lg:col-span-5 flex flex-col items-center gap-5">
                        <!-- Album Art + Peeking Spinning Vinyl Disc -->
                        <div class="relative flex items-center justify-center w-full max-w-[300px]">
                            <!-- Peeking Vinyl Disc -->
                            <div
                                class="w-40 h-40 sm:w-44 sm:h-44 rounded-full bg-gradient-to-br from-slate-900 via-slate-800 to-black border-4 border-slate-700/80 shadow-2xl flex items-center justify-center -mr-14 sm:-mr-16 transition-transform duration-500"
                                :class="isPlaying ? 'swara-spin translate-x-4' : 'swara-spin-paused translate-x-1'"
                            >
                                <div class="w-28 h-28 rounded-full border border-white/10 flex items-center justify-center">
                                    <div class="w-14 h-14 rounded-full bg-[#006c3a] border-2 border-emerald-300/60 flex items-center justify-center">
                                        <div class="w-3.5 h-3.5 rounded-full bg-slate-950" />
                                    </div>
                                </div>
                            </div>

                            <!-- Album Cover Square -->
                            <div class="relative z-10 w-44 h-44 sm:w-48 sm:h-48 rounded-md overflow-hidden border-2 border-white/20 shadow-2xl bg-emerald-950 shrink-0">
                                <img
                                    v-if="currentAudio.cover_image"
                                    :src="currentAudio.cover_image"
                                    :alt="currentAudio.title"
                                    class="w-full h-full object-cover"
                                />
                                <div v-else class="w-full h-full flex items-center justify-center bg-[#024425]">
                                    <Headphones class="w-14 h-14 text-emerald-300/50" />
                                </div>

                                <!-- Live Equalizer Overlay Badge -->
                                <div
                                    v-if="isPlaying"
                                    class="absolute bottom-2.5 left-2.5 px-2 py-1 rounded-xs bg-black/75 backdrop-blur-xs flex items-end gap-0.5 h-6"
                                >
                                    <span class="w-1 bg-emerald-400 rounded-full swara-eq-1" />
                                    <span class="w-1 bg-emerald-400 rounded-full swara-eq-2" />
                                    <span class="w-1 bg-emerald-400 rounded-full swara-eq-3" />
                                    <span class="w-1 bg-emerald-400 rounded-full swara-eq-2" />
                                </div>
                            </div>
                        </div>

                        <!-- Animated Retro-Modern Dual-Reel Cassette Deck -->
                        <div class="w-full max-w-[300px] rounded-sm bg-slate-950/80 border border-emerald-500/30 px-4 py-2.5 shadow-inner">
                            <div class="flex items-center justify-between text-[9px] font-extrabold uppercase tracking-widest text-emerald-300/90 mb-2">
                                <span>SWARA TAPE • EP.{{ String(currentAudio.episode_number).padStart(2, '0') }}</span>
                                <span :class="isPlaying ? 'text-emerald-400' : 'text-slate-400'">
                                    {{ isPlaying ? '● PLAYING' : '❚❚ PAUSED' }}
                                </span>
                            </div>
                            <div class="relative rounded-xs bg-slate-900 border border-white/10 px-4 py-2 flex items-center justify-between gap-3">
                                <!-- Left Spool -->
                                <div
                                    class="w-9 h-9 rounded-full border-2 border-emerald-400/80 bg-slate-950 flex items-center justify-center relative"
                                    :class="isPlaying ? 'swara-spin' : 'swara-spin-paused'"
                                >
                                    <span class="w-1.5 h-6 bg-emerald-400/80 rounded-full absolute" />
                                    <span class="w-6 h-1.5 bg-emerald-400/80 rounded-full absolute" />
                                    <span class="w-3 h-3 rounded-full bg-slate-900 border border-emerald-300 z-10" />
                                </div>

                                <!-- Tape Window -->
                                <div class="flex-1 h-4 rounded-xs bg-black/70 border border-white/10 overflow-hidden relative flex items-center px-1.5">
                                    <div
                                        class="h-1.5 rounded-full bg-gradient-to-r from-emerald-500 to-emerald-300 transition-all duration-300"
                                        :style="{ width: `${Math.max(8, progressPercent)}%` }"
                                    />
                                </div>

                                <!-- Right Spool -->
                                <div
                                    class="w-9 h-9 rounded-full border-2 border-emerald-400/80 bg-slate-950 flex items-center justify-center relative"
                                    :class="isPlaying ? 'swara-spin' : 'swara-spin-paused'"
                                >
                                    <span class="w-1.5 h-6 bg-emerald-400/80 rounded-full absolute" />
                                    <span class="w-6 h-1.5 bg-emerald-400/80 rounded-full absolute" />
                                    <span class="w-3 h-3 rounded-full bg-slate-900 border border-emerald-300 z-10" />
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- RIGHT: TRACK INFO + SCRUBBER + SPOTIFY CONTROLS -->
                    <div class="lg:col-span-7 space-y-5">
                        <div class="space-y-2">
                            <div class="flex flex-wrap items-center gap-2">
                                <span class="px-2.5 py-0.5 rounded-xs bg-emerald-500/25 border border-emerald-400/40 text-emerald-200 text-[10px] font-extrabold uppercase tracking-wider">
                                    Episode #{{ currentAudio.episode_number }}
                                </span>
                                <span class="px-2.5 py-0.5 rounded-xs bg-white/10 text-emerald-100 text-[10px] font-bold">
                                    {{ currentAudio.category }}
                                </span>
                                <span class="text-[11px] text-emerald-200/80 font-medium inline-flex items-center gap-1">
                                    <Calendar class="w-3 h-3" /> {{ currentAudio.published_date }}
                                </span>
                            </div>

                            <h2 class="text-xl sm:text-2xl font-extrabold leading-snug text-white">
                                {{ currentAudio.title }}
                            </h2>
                            <p class="text-xs sm:text-sm font-semibold text-emerald-200/90">
                                {{ currentAudio.host_or_guest }}
                            </p>
                            <p class="text-xs text-slate-200/85 leading-relaxed line-clamp-3">
                                {{ currentAudio.description }}
                            </p>
                        </div>

                        <!-- Progress Scrubber -->
                        <div class="space-y-1.5">
                            <input
                                type="range"
                                min="0"
                                :max="duration || 100"
                                step="0.1"
                                :value="currentTime"
                                class="w-full h-1.5 rounded-full accent-emerald-400 cursor-pointer bg-white/20"
                                aria-label="Seek audio"
                                @input="onScrub"
                            />
                            <div class="flex items-center justify-between text-[11px] font-mono text-emerald-200/90 tabular-nums">
                                <span>{{ formatSec(currentTime) }}</span>
                                <span>{{ duration > 0 ? formatSec(duration) : currentAudio.duration_label }}</span>
                            </div>
                        </div>

                        <!-- Playback Controls Row -->
                        <div class="flex flex-wrap items-center justify-between gap-4 pt-1">
                            <div class="flex items-center gap-2 sm:gap-3">
                                <button
                                    type="button"
                                    class="p-2 rounded-full hover:bg-white/10 text-emerald-100 cursor-pointer transition-colors"
                                    title="Episode Sebelumnya"
                                    @click="playPrev"
                                >
                                    <SkipBack class="w-5 h-5" />
                                </button>
                                <button
                                    type="button"
                                    class="p-2 rounded-full hover:bg-white/10 text-emerald-100 cursor-pointer transition-colors"
                                    title="Mundur 15 detik"
                                    @click="seekBy(-15)"
                                >
                                    <RotateCcw class="w-4 h-4" />
                                </button>
                                <button
                                    type="button"
                                    class="w-13 h-13 rounded-full bg-emerald-500 hover:bg-emerald-400 text-[#022c18] flex items-center justify-center shadow-lg cursor-pointer transition-transform active:scale-95"
                                    :aria-label="isPlaying ? 'Jeda' : 'Putar'"
                                    @click="togglePlay"
                                >
                                    <Pause v-if="isPlaying" class="w-6 h-6 fill-current" />
                                    <Play v-else class="w-6 h-6 fill-current ml-0.5" />
                                </button>
                                <button
                                    type="button"
                                    class="p-2 rounded-full hover:bg-white/10 text-emerald-100 cursor-pointer transition-colors"
                                    title="Maju 15 detik"
                                    @click="seekBy(15)"
                                >
                                    <RotateCw class="w-4 h-4" />
                                </button>
                                <button
                                    type="button"
                                    class="p-2 rounded-full hover:bg-white/10 text-emerald-100 cursor-pointer transition-colors"
                                    title="Episode Berikutnya"
                                    @click="playNext"
                                >
                                    <SkipForward class="w-5 h-5" />
                                </button>
                            </div>

                            <!-- Speed & Volume -->
                            <div class="flex items-center gap-3">
                                <button
                                    type="button"
                                    class="px-2.5 py-1 rounded-xs bg-white/10 hover:bg-white/20 text-[11px] font-extrabold text-emerald-200 tabular-nums cursor-pointer"
                                    title="Kecepatan Putar"
                                    @click="cycleSpeed"
                                >
                                    {{ playbackRate }}x
                                </button>

                                <div class="flex items-center gap-1.5">
                                    <button
                                        type="button"
                                        class="p-1.5 rounded-sm hover:bg-white/10 text-emerald-200 cursor-pointer"
                                        @click="toggleMute"
                                    >
                                        <VolumeX v-if="isMuted || volume === 0" class="w-4 h-4" />
                                        <Volume2 v-else class="w-4 h-4" />
                                    </button>
                                    <input
                                        type="range"
                                        min="0"
                                        max="1"
                                        step="0.05"
                                        :value="isMuted ? 0 : volume"
                                        class="w-20 h-1 accent-emerald-400 cursor-pointer"
                                        aria-label="Volume"
                                        @input="onVolumeChange"
                                    />
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- PLAYLIST & VIDEO PODCAST TABS -->
        <section class="max-w-7xl mx-auto px-4 sm:px-8 py-8 sm:py-10 space-y-6 pb-24">
            <!-- Mode Tabs -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-slate-200 pb-3">
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        :class="[
                            activeTab === 'audio'
                                ? 'bg-[#024425] text-white shadow-xs'
                                : 'bg-slate-100 text-slate-700 hover:bg-emerald-50 hover:text-[#024425]',
                            'inline-flex items-center gap-2 px-4 py-2.5 rounded-sm text-xs font-bold cursor-pointer transition-colors',
                        ]"
                        @click="activeTab = 'audio'"
                    >
                        <Headphones class="w-4 h-4" />
                        <span>Audio Podcast ({{ audioEpisodes.length }})</span>
                    </button>
                    <button
                        type="button"
                        :class="[
                            activeTab === 'video'
                                ? 'bg-[#024425] text-white shadow-xs'
                                : 'bg-slate-100 text-slate-700 hover:bg-emerald-50 hover:text-[#024425]',
                            'inline-flex items-center gap-2 px-4 py-2.5 rounded-sm text-xs font-bold cursor-pointer transition-colors',
                        ]"
                        @click="activeTab = 'video'"
                    >
                        <Video class="w-4 h-4" />
                        <span>Video Podcast ({{ videoEpisodes.length }})</span>
                    </button>
                </div>

                <!-- Search (Audio Tab) -->
                <div v-if="activeTab === 'audio'" class="relative w-full sm:w-64">
                    <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                    <input
                        v-model="searchQuery"
                        type="text"
                        placeholder="Cari episode, topik, narasumber..."
                        class="w-full pl-8 pr-3 py-2 rounded-sm border border-slate-200 bg-white text-xs outline-none focus:border-[#006c3a]"
                    />
                </div>
            </div>

            <!-- TAB 1: AUDIO PODCAST PLAYLIST (SPOTIFY TRACKLIST) -->
            <div v-if="activeTab === 'audio'" class="space-y-4">
                <!-- Category Pills -->
                <div class="flex flex-wrap items-center gap-1.5">
                    <button
                        type="button"
                        :class="[
                            activeCategory === 'all' ? 'bg-[#024425] text-white' : 'bg-white border border-slate-200 text-slate-700 hover:bg-emerald-50',
                            'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                        ]"
                        @click="activeCategory = 'all'"
                    >
                        Semua Topik ({{ audioEpisodes.length }})
                    </button>
                    <button
                        v-for="cat in categories"
                        :key="cat"
                        type="button"
                        :class="[
                            activeCategory === cat ? 'bg-[#024425] text-white' : 'bg-white border border-slate-200 text-slate-700 hover:bg-emerald-50',
                            'px-3 py-1.5 rounded-xs text-[11px] font-bold cursor-pointer',
                        ]"
                        @click="activeCategory = cat"
                    >
                        {{ cat }}
                    </button>
                </div>

                <!-- Spotify Tracklist Table -->
                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="hidden sm:grid grid-cols-12 gap-3 px-5 py-3 bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                        <div class="col-span-1">#</div>
                        <div class="col-span-6">Episode &amp; Narasumber</div>
                        <div class="col-span-3">Topik</div>
                        <div class="col-span-2 text-right inline-flex items-center justify-end gap-1">
                            <Clock class="w-3 h-3" /> Durasi
                        </div>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li
                            v-for="ep in filteredAudio"
                            :key="ep.id"
                            :class="[
                                currentAudio?.id === ep.id ? 'bg-emerald-50/80' : 'hover:bg-slate-50/80',
                                'grid grid-cols-12 gap-3 items-center px-4 sm:px-5 py-3.5 cursor-pointer transition-colors group',
                            ]"
                            @click="selectAndPlayEpisode(ep)"
                        >
                            <!-- Play Indicator / Episode # -->
                            <div class="col-span-2 sm:col-span-1 flex items-center">
                                <button
                                    type="button"
                                    :class="[
                                        currentAudio?.id === ep.id
                                            ? 'bg-[#024425] text-white'
                                            : 'bg-slate-100 text-slate-700 group-hover:bg-[#024425] group-hover:text-white',
                                        'w-8 h-8 rounded-full flex items-center justify-center transition-colors cursor-pointer shrink-0',
                                    ]"
                                >
                                    <Pause v-if="currentAudio?.id === ep.id && isPlaying" class="w-3.5 h-3.5 fill-current" />
                                    <Play v-else class="w-3.5 h-3.5 fill-current ml-0.5" />
                                </button>
                            </div>

                            <!-- Cover + Title -->
                            <div class="col-span-10 sm:col-span-6 flex items-center gap-3 min-w-0">
                                <div class="w-11 h-11 rounded-xs overflow-hidden bg-slate-100 border border-slate-200 shrink-0">
                                    <img v-if="ep.cover_image" :src="ep.cover_image" :alt="ep.title" class="w-full h-full object-cover" />
                                    <div v-else class="w-full h-full flex items-center justify-center text-[#024425]">
                                        <Disc3 class="w-5 h-5" />
                                    </div>
                                </div>
                                <div class="min-w-0">
                                    <h3
                                        :class="[
                                            currentAudio?.id === ep.id ? 'text-[#024425]' : 'text-slate-900',
                                            'text-xs sm:text-sm font-extrabold truncate',
                                        ]"
                                    >
                                        Ep. {{ ep.episode_number }} — {{ ep.title }}
                                    </h3>
                                    <p class="text-[11px] text-slate-500 truncate">{{ ep.host_or_guest }}</p>
                                </div>
                            </div>

                            <!-- Category -->
                            <div class="hidden sm:block sm:col-span-3">
                                <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                    {{ ep.category }}
                                </span>
                            </div>

                            <!-- Duration -->
                            <div class="hidden sm:flex sm:col-span-2 items-center justify-end gap-2 text-xs font-bold text-slate-600 tabular-nums">
                                <span v-if="currentAudio?.id === ep.id && isPlaying" class="text-[10px] font-extrabold text-[#006c3a] uppercase">
                                    Diputar
                                </span>
                                <span>{{ ep.duration_label }}</span>
                            </div>
                        </li>
                    </ul>
                </div>
            </div>

            <!-- TAB 2: VIDEO PODCAST (SWARA BAPPERIDA TV) -->
            <div v-else class="space-y-6">
                <div v-if="currentVideo && toYoutubeEmbed(currentVideo.youtube_url)" class="grid grid-cols-1 lg:grid-cols-12 gap-5">
                    <div class="lg:col-span-8 bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <div class="aspect-video w-full bg-slate-950">
                            <iframe
                                :src="toYoutubeEmbed(currentVideo.youtube_url)!"
                                :title="currentVideo.title"
                                class="w-full h-full"
                                frameborder="0"
                                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                                allowfullscreen
                            />
                        </div>
                        <div class="p-5 space-y-2">
                            <div class="flex flex-wrap items-center gap-2">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold uppercase">
                                    Video Ep. #{{ currentVideo.episode_number }}
                                </span>
                                <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] text-[10px] font-bold">
                                    {{ currentVideo.category }}
                                </span>
                                <span class="text-[11px] text-slate-500">{{ currentVideo.duration_label }} • {{ currentVideo.published_date }}</span>
                            </div>
                            <h3 class="text-base sm:text-lg font-extrabold text-slate-900">{{ currentVideo.title }}</h3>
                            <p class="text-xs font-semibold text-[#006c3a]">{{ currentVideo.host_or_guest }}</p>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">{{ currentVideo.description }}</p>
                        </div>
                    </div>

                    <div class="lg:col-span-4 space-y-3">
                        <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Daftar Video Podcast ({{ videoEpisodes.length }})
                        </h4>
                        <button
                            v-for="(vid, idx) in videoEpisodes"
                            :key="vid.id"
                            type="button"
                            :class="[
                                activeVideoIndex === idx
                                    ? 'bg-emerald-50 border-[#024425]'
                                    : 'bg-white border-slate-200 hover:bg-slate-50',
                                'w-full text-left rounded-md border p-3 flex items-start gap-3 transition-colors cursor-pointer',
                            ]"
                            @click="activeVideoIndex = idx"
                        >
                            <div class="w-20 aspect-video rounded-xs overflow-hidden bg-slate-200 shrink-0 relative">
                                <img v-if="vid.cover_image" :src="vid.cover_image" :alt="vid.title" class="w-full h-full object-cover" />
                                <span class="absolute bottom-1 right-1 px-1 py-0.2 bg-black/80 text-white text-[9px] font-bold rounded-xs">
                                    {{ vid.duration_label }}
                                </span>
                            </div>
                            <div class="min-w-0 space-y-0.5">
                                <span class="text-[10px] font-bold text-[#006c3a] uppercase">Ep. #{{ vid.episode_number }} • {{ vid.category }}</span>
                                <div class="text-xs font-extrabold text-slate-900 line-clamp-2">{{ vid.title }}</div>
                            </div>
                        </button>
                    </div>
                </div>
            </div>
        </section>

        <!-- STICKY BOTTOM SPOTIFY MINI-BAR (Saat Audio Sedang Diputar) -->
        <div
            v-if="currentAudio && isPlaying"
            class="fixed bottom-0 inset-x-0 z-50 bg-[#061810]/95 backdrop-blur-md border-t border-emerald-500/30 text-white px-4 sm:px-8 py-2.5 shadow-2xl"
        >
            <div class="max-w-7xl mx-auto flex items-center justify-between gap-4">
                <div class="flex items-center gap-3 min-w-0">
                    <img
                        v-if="currentAudio.cover_image"
                        :src="currentAudio.cover_image"
                        :alt="currentAudio.title"
                        class="w-10 h-10 rounded-xs object-cover border border-white/20 shrink-0"
                    />
                    <div class="min-w-0">
                        <div class="text-xs font-extrabold truncate">{{ currentAudio.title }}</div>
                        <div class="text-[10px] text-emerald-300 truncate">{{ currentAudio.host_or_guest }}</div>
                    </div>
                </div>

                <div class="flex items-center gap-2 shrink-0">
                    <span class="hidden sm:inline text-[11px] font-mono text-emerald-200 tabular-nums">
                        {{ formatSec(currentTime) }} / {{ duration > 0 ? formatSec(duration) : currentAudio.duration_label }}
                    </span>
                    <button
                        type="button"
                        class="w-9 h-9 rounded-full bg-emerald-500 hover:bg-emerald-400 text-[#022c18] flex items-center justify-center cursor-pointer"
                        @click="togglePlay"
                    >
                        <Pause class="w-4 h-4 fill-current" />
                    </button>
                    <button
                        type="button"
                        class="p-1.5 rounded-full hover:bg-white/10 text-emerald-200 cursor-pointer"
                        @click="playNext"
                    >
                        <SkipForward class="w-4 h-4" />
                    </button>
                </div>
            </div>
        </div>
    </PublicLayout>
</template>

<style scoped>
@keyframes swaraSpin {
    from {
        transform: rotate(0deg);
    }
    to {
        transform: rotate(360deg);
    }
}
.swara-spin {
    animation: swaraSpin 6s linear infinite;
}
.swara-spin-paused {
    animation: swaraSpin 6s linear infinite;
    animation-play-state: paused;
}

@keyframes eqBounce {
    0%, 100% {
        height: 4px;
    }
    50% {
        height: 16px;
    }
}
.swara-eq-1 {
    animation: eqBounce 0.65s ease-in-out infinite;
}
.swara-eq-2 {
    animation: eqBounce 0.45s ease-in-out infinite 0.15s;
}
.swara-eq-3 {
    animation: eqBounce 0.8s ease-in-out infinite 0.3s;
}
</style>

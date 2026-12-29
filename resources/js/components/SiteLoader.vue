<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { usePage } from '@inertiajs/vue3';

interface LoaderSettings {
    loader_enabled?: boolean;
    loader_mode?: string;
    loader_logo_path?: string | null;
    loader_animation?: string;
    loader_title?: string;
    loader_subtitle?: string;
}

interface Props {
    preview?: boolean;
    overrideMode?: string;
    overrideLogo?: string | null;
    overrideAnimation?: string;
    overrideTitle?: string;
    overrideSubtitle?: string;
}

const props = withDefaults(defineProps<Props>(), {
    preview: false,
});

const page = usePage();
const sharedSettings = computed<LoaderSettings>(
    () => (page.props.siteSettings as LoaderSettings | undefined) ?? {}
);

const isEnabled = computed(() =>
    props.preview ? true : sharedSettings.value.loader_enabled !== false
);

const activeMode = computed(() => {
    const mode = props.preview
        ? props.overrideMode || 'elephant_barbell'
        : sharedSettings.value.loader_mode || 'elephant_barbell';
    const logo = props.preview ? props.overrideLogo : sharedSettings.value.loader_logo_path;
    if (mode === 'custom_logo' && logo) return 'custom_logo';
    return 'elephant_barbell';
});

const logoUrl = computed(() =>
    props.preview ? props.overrideLogo : sharedSettings.value.loader_logo_path
);

const animationStyle = computed(() =>
    props.preview
        ? props.overrideAnimation || 'float'
        : sharedSettings.value.loader_animation || 'float'
);

const loaderTitle = computed(() =>
    props.preview
        ? props.overrideTitle || 'BAPPERIDA Kabupaten Pringsewu'
        : sharedSettings.value.loader_title || 'BAPPERIDA Kabupaten Pringsewu'
);

const loaderSubtitle = computed(() =>
    props.preview
        ? props.overrideSubtitle || 'Memuat Portal Perencanaan, Riset & Inovasi Daerah...'
        : sharedSettings.value.loader_subtitle || 'Memuat Portal Perencanaan, Riset & Inovasi Daerah...'
);

// Tampil otomatis hanya sekali saat pemuatan awal halaman penuh (bukan setiap pindah rute SPA Inertia)
const g = globalThis as { __bapperidaInitialLoaded?: boolean };
const isVisible = ref<boolean>(props.preview ? true : !g.__bapperidaInitialLoaded);
const isFadingOut = ref(false);

onMounted(() => {
    if (props.preview) return;
    if (!isEnabled.value || g.__bapperidaInitialLoaded) {
        isVisible.value = false;
        return;
    }

    const finishLoading = () => {
        g.__bapperidaInitialLoaded = true;
        setTimeout(() => {
            isFadingOut.value = true;
            setTimeout(() => {
                isVisible.value = false;
            }, 380);
        }, 850);
    };

    if (document.readyState === 'complete') {
        finishLoading();
    } else {
        window.addEventListener('load', finishLoading, { once: true });
        // Failsafe maksimal 2.4 detik
        setTimeout(finishLoading, 2400);
    }
});
</script>

<template>
    <div
        v-if="isEnabled && isVisible"
        :class="[
            preview
                ? 'relative w-full rounded-md border border-slate-200 overflow-hidden py-10 px-6'
                : 'fixed inset-0 z-[9999]',
            isFadingOut ? 'opacity-0 pointer-events-none' : 'opacity-100',
            'flex flex-col items-center justify-center bg-gradient-to-b from-white via-[#F8FAFC] to-emerald-50/40 transition-opacity duration-400 select-none',
        ]"
        role="status"
        aria-live="polite"
    >
        <!-- Subtle Tapis Lampung Watermark -->
        <div
            class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
            style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
            aria-hidden="true"
        />

        <div class="relative z-10 flex flex-col items-center text-center max-w-sm px-4">
            <!-- MODE 1: ANIMASI IKONIK GAJAH PRINGSEWU MENGANGKAT BARBEL -->
            <div v-if="activeMode === 'elephant_barbell'" class="relative w-44 h-44 flex items-center justify-center">
                <!-- Soft Emerald Halo Ring -->
                <div class="absolute inset-2 rounded-full border-2 border-dashed border-[#006c3a]/20 loader-halo-spin" />
                <div class="absolute inset-5 rounded-full bg-emerald-50/70 blur-md" />

                <!-- SVG Tugu Gajah Pringsewu Mengangkat Barbel -->
                <svg
                    viewBox="0 0 220 220"
                    class="relative z-10 w-40 h-40 drop-shadow-[0_6px_14px_rgba(2,68,37,0.18)]"
                    fill="none"
                    xmlns="http://www.w3.org/2000/svg"
                    aria-label="Animasi Gajah Pringsewu Mengangkat Barbel"
                >
                    <defs>
                        <linearGradient id="emeraldGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                            <stop offset="0%" stop-color="#006c3a" />
                            <stop offset="100%" stop-color="#024425" />
                        </linearGradient>
                        <linearGradient id="goldGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                            <stop offset="0%" stop-color="#F5D061" />
                            <stop offset="55%" stop-color="#D4AF37" />
                            <stop offset="100%" stop-color="#A67C00" />
                        </linearGradient>
                    </defs>

                    <!-- KELOMPOK BARBEL YANG DIANGKAT NAIK-TURUN -->
                    <g class="barbell-lift-group">
                        <!-- Garis kilau energi angkatan -->
                        <path d="M98 19 L95 11" stroke="#D4AF37" stroke-width="2" stroke-linecap="round" class="spark-pulse" />
                        <path d="M112 16 L112 8" stroke="#006c3a" stroke-width="2" stroke-linecap="round" class="spark-pulse" />
                        <path d="M126 19 L129 11" stroke="#D4AF37" stroke-width="2" stroke-linecap="round" class="spark-pulse" />

                        <!-- Batang Barbel -->
                        <line
                            x1="76"
                            y1="32"
                            x2="148"
                            y2="46"
                            stroke="url(#goldGrad)"
                            stroke-width="4.5"
                            stroke-linecap="round"
                        />
                        <!-- Piringan Barbel Kiri (Besar + Dalam) -->
                        <circle cx="76" cy="32" r="14" fill="url(#emeraldGrad)" stroke="url(#goldGrad)" stroke-width="2.5" />
                        <circle cx="76" cy="32" r="6" fill="url(#goldGrad)" />
                        <circle cx="76" cy="32" r="2.2" fill="#024425" />

                        <!-- Piringan Barbel Kanan (Besar + Dalam) -->
                        <circle cx="148" cy="46" r="14" fill="url(#emeraldGrad)" stroke="url(#goldGrad)" stroke-width="2.5" />
                        <circle cx="148" cy="46" r="6" fill="url(#goldGrad)" />
                        <circle cx="148" cy="46" r="2.2" fill="#024425" />

                        <!-- Ujung Belalai Melingkar Memegang Barbel -->
                        <path
                            d="M112 72 C121 66 125 56 120 44 C118 39 113 37 110 40 C107 43 109 47 113 46"
                            stroke="url(#emeraldGrad)"
                            stroke-width="7.5"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            fill="none"
                        />
                    </g>

                    <!-- TUBUH GAJAH PRINGSEWU -->
                    <g class="elephant-body-group">
                        <!-- Ekor -->
                        <path
                            d="M73 104 Q66 112 68 122"
                            stroke="#024425"
                            stroke-width="3"
                            stroke-linecap="round"
                            fill="none"
                        />
                        <!-- Kaki Belakang & Depan berdiri gagah di atas bola dunia -->
                        <path
                            d="M76 108 L75 130 Q75 133 80 133 L86 133 L88 117 L105 117 L107 133 L114 133 Q118 133 118 129 L118 106 Z"
                            fill="url(#emeraldGrad)"
                        />
                        <!-- Badan Gajah -->
                        <path
                            d="M72 106 C72 86 88 76 108 78 C118 79 125 86 125 97 C125 109 116 117 104 117 L82 117 C75 117 72 112 72 106 Z"
                            fill="url(#emeraldGrad)"
                        />
                        <!-- Kepala Gajah -->
                        <circle cx="115" cy="84" r="14.5" fill="url(#emeraldGrad)" />
                        <!-- Telinga Gajah (dengan aksen emas halus) -->
                        <path
                            d="M107 75 C97 73 92 84 96 95 C99 101 107 100 110 92 Z"
                            fill="#01351c"
                            stroke="#D4AF37"
                            stroke-width="1.2"
                        />
                        <!-- Gading Melengkung Khas Gajah Lampung -->
                        <path
                            d="M123 90 Q135 92 142 84 Q134 96 122 94 Z"
                            fill="#FFFDF5"
                            stroke="#D4AF37"
                            stroke-width="1"
                        />
                        <!-- Mata -->
                        <circle cx="121" cy="81" r="1.7" fill="#F5D061" />
                    </g>

                    <!-- BOLA DUNIA DI BAWAH KAKI GAJAH -->
                    <g>
                        <circle cx="98" cy="144" r="16" fill="#065F46" stroke="url(#goldGrad)" stroke-width="2" />
                        <ellipse cx="98" cy="144" rx="7" ry="16" stroke="#A7F3D0" stroke-width="1" stroke-opacity="0.55" fill="none" />
                        <line x1="82" y1="144" x2="114" y2="144" stroke="#A7F3D0" stroke-width="1" stroke-opacity="0.55" />
                        <path d="M85 137 Q98 141 111 137" stroke="#A7F3D0" stroke-width="1" stroke-opacity="0.45" fill="none" />
                        <path d="M85 151 Q98 147 111 151" stroke="#A7F3D0" stroke-width="1" stroke-opacity="0.45" fill="none" />
                    </g>

                    <!-- MAHKOTA SIGER LAMPUNG & PEDESTAL TUGU PRINGSEWU -->
                    <g>
                        <!-- Sayap Siger Kiri & Kanan -->
                        <path
                            d="M52 152 L65 178 L131 178 L144 152 L131 163 L121 153 L112 162 L98 156 L84 162 L75 153 L65 163 Z"
                            fill="url(#goldGrad)"
                            stroke="#024425"
                            stroke-width="1.6"
                            stroke-linejoin="round"
                        />
                        <!-- Pilar Pedestal Tengah -->
                        <rect x="74" y="164" width="48" height="22" rx="2" fill="url(#emeraldGrad)" stroke="url(#goldGrad)" stroke-width="1.6" />
                        <!-- Garis Ornamen Tapis pada Pedestal -->
                        <line x1="78" y1="171" x2="118" y2="171" stroke="#F5D061" stroke-width="1.2" stroke-dasharray="3 2" />
                        <line x1="78" y1="179" x2="118" y2="179" stroke="#F5D061" stroke-width="1.2" stroke-dasharray="3 2" />
                        <!-- Tangga Undakan Tugu -->
                        <rect x="60" y="186" width="76" height="7" rx="1.5" fill="#024425" stroke="url(#goldGrad)" stroke-width="1.2" />
                        <rect x="48" y="193" width="100" height="8" rx="2" fill="url(#goldGrad)" />
                        <rect x="38" y="201" width="120" height="6" rx="2" fill="#024425" />
                    </g>
                </svg>
            </div>

            <!-- MODE 2: LOGO KUSTOM UNGGAHAN SUPER ADMIN -->
            <div v-else class="relative w-36 h-36 flex items-center justify-center">
                <div
                    v-if="animationStyle === 'spin_ring'"
                    class="absolute inset-0 rounded-full border-3 border-emerald-100 border-t-[#024425] border-r-[#006c3a] animate-spin"
                />
                <div
                    v-else
                    class="absolute inset-2 rounded-full bg-emerald-100/50 blur-md"
                />
                <img
                    v-if="logoUrl"
                    :src="logoUrl"
                    :alt="loaderTitle"
                    :class="[
                        animationStyle === 'pulse'
                            ? 'animate-pulse'
                            : animationStyle === 'bounce'
                              ? 'animate-bounce'
                              : animationStyle === 'float'
                                ? 'loader-float'
                                : '',
                        'relative z-10 max-w-24 max-h-24 object-contain drop-shadow-md',
                    ]"
                />
            </div>

            <!-- Brand Title & Subtitle -->
            <div class="mt-4 space-y-1">
                <h2 class="text-sm sm:text-base font-extrabold text-[#024425] tracking-tight">
                    {{ loaderTitle }}
                </h2>
                <p class="text-[11px] sm:text-xs font-medium text-slate-500">
                    {{ loaderSubtitle }}
                </p>
            </div>

            <!-- Sleek Emerald Progress Bar -->
            <div class="mt-4 w-44 h-1 rounded-full bg-emerald-100 overflow-hidden">
                <div class="h-full w-1/2 rounded-full bg-gradient-to-r from-[#024425] via-[#006c3a] to-[#D4AF37] loader-progress-bar" />
            </div>
        </div>
    </div>
</template>

<style scoped>
@keyframes barbellLift {
    0%, 100% {
        transform: translateY(3px) rotate(-1.5deg);
    }
    50% {
        transform: translateY(-9px) rotate(1.5deg);
    }
}

.barbell-lift-group {
    transform-origin: 112px 72px;
    animation: barbellLift 1.35s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite;
}

@keyframes elephantEffort {
    0%, 100% {
        transform: scaleY(0.985) translateY(1.5px);
    }
    50% {
        transform: scaleY(1.015) translateY(-1.5px);
    }
}

.elephant-body-group {
    transform-origin: 98px 132px;
    animation: elephantEffort 1.35s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite;
}

@keyframes sparkPulse {
    0%, 100% {
        opacity: 0.15;
        transform: scale(0.85);
    }
    50% {
        opacity: 1;
        transform: scale(1.15);
    }
}

.spark-pulse {
    transform-origin: 112px 15px;
    animation: sparkPulse 1.35s ease-in-out infinite;
}

@keyframes loaderHaloSpin {
    from {
        transform: rotate(0deg);
    }
    to {
        transform: rotate(360deg);
    }
}

.loader-halo-spin {
    animation: loaderHaloSpin 18s linear infinite;
}

@keyframes loaderFloat {
    0%, 100% {
        transform: translateY(4px);
    }
    50% {
        transform: translateY(-7px);
    }
}

.loader-float {
    animation: loaderFloat 1.6s ease-in-out infinite;
}

@keyframes loaderProgress {
    0% {
        transform: translateX(-100%);
    }
    100% {
        transform: translateX(220%);
    }
}

.loader-progress-bar {
    animation: loaderProgress 1.3s ease-in-out infinite;
}
</style>

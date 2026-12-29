<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    ExternalLink,
    ArrowRight,
    ClipboardList,
    FileSearch,
    Info,
    X,
    CheckCircle2,
    ShieldCheck,
} from 'lucide-vue-next';

interface PopupConfig {
    enabled: boolean;
    title: string;
    subtitle: string;
    image_path: string;
    link_url: string | null;
}

interface Props {
    popup: PopupConfig;
}

const props = defineProps<Props>();

// Selalu tampilkan popup ketika halaman dibuka jika diaktifkan melalui CMS
const isPopupOpen = ref<boolean>(Boolean(props.popup?.enabled));

const handleKeyDown = (e: KeyboardEvent) => {
    if (e.key === 'Escape' && isPopupOpen.value) {
        isPopupOpen.value = false;
    }
};

onMounted(() => {
    window.addEventListener('keydown', handleKeyDown);
});

onBeforeUnmount(() => {
    window.removeEventListener('keydown', handleKeyDown);
});
</script>

<template>
    <Head>
        <title>Pengajuan Data &amp; Informasi Publik - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Akses cepat layanan Pengajuan Data pembangunan melalui E-Musrenbang dan Permohonan Informasi Publik PPID Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Pengajuan Data">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <Link href="/layanan" class="hover:text-[#024425] font-medium transition-colors">
                        Layanan
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Pengajuan Data</span>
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
            <div class="relative z-10 max-w-6xl mx-auto px-4 sm:px-8 text-center space-y-3">
                <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                    Layanan Publik &amp; Keterbukaan Informasi
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] leading-tight">
                    Pengajuan Data &amp; Informasi Publik
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-2xl mx-auto leading-relaxed">
                    Pilih kanal resmi untuk menyampaikan usulan perencanaan pembangunan daerah melalui E-Musrenbang atau mengajukan permohonan informasi publik melalui PPID Kabupaten Pringsewu.
                </p>

                <div v-if="props.popup?.image_path" class="pt-2">
                    <button
                        type="button"
                        class="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-white/95 hover:bg-emerald-50 border border-emerald-200/90 text-[#024425] text-xs font-bold shadow-2xs transition-colors cursor-pointer"
                        @click="isPopupOpen = true"
                    >
                        <Info class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Infografis Alur Permohonan Informasi Publik</span>
                    </button>
                </div>
            </div>
        </section>

        <!-- Main Content: 2 Shortcut Widgets -->
        <main class="py-12 sm:py-16 bg-[#F8FAFC]">
            <div class="max-w-5xl mx-auto px-4 sm:px-8">
                <div class="grid grid-cols-1 md:grid-cols-2 gap-7 items-stretch">
                    <!-- SHORTCUT 1: E-MUSRENBANG -->
                    <Link
                        href="/e-musrenbang"
                        class="group relative bg-white rounded-2xl border border-slate-200/90 shadow-xs hover:shadow-xl hover:shadow-emerald-900/5 hover:border-[#006c3a]/50 hover:-translate-y-1 transition-all duration-300 flex flex-col overflow-hidden"
                    >
                        <div class="relative px-7 pt-8 pb-7 bg-gradient-to-br from-emerald-50/90 via-white to-slate-50/80 border-b border-emerald-100/80 flex flex-col items-center justify-center min-h-[176px]">
                            <div
                                class="absolute top-0 right-0 w-36 h-36 bg-emerald-200/25 rounded-full blur-2xl pointer-events-none"
                                aria-hidden="true"
                            />
                            <span class="inline-flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase text-[#024425] bg-white/90 border border-emerald-200/80 px-3 py-1 rounded-full mb-5 shadow-2xs">
                                <ClipboardList class="w-3.5 h-3.5 text-[#006c3a]" />
                                Perencanaan Partisipatif
                            </span>
                            <div class="flex items-center gap-4 bg-white/95 px-6 py-3.5 rounded-xl border border-emerald-100/90 shadow-2xs group-hover:scale-[1.03] transition-transform duration-300">
                                <img
                                    src="/images/shortcuts/13-e-musrenbang.png"
                                    alt="Ikon E-Musrenbang Kabupaten Pringsewu"
                                    class="h-14 w-14 object-contain shrink-0"
                                />
                                <div class="text-left">
                                    <span class="block text-lg font-extrabold tracking-tight text-[#024425] leading-none">
                                        E-Musrenbang
                                    </span>
                                    <span class="block text-[11px] font-semibold text-[#006c3a] mt-1">
                                        RKPD Kabupaten Pringsewu
                                    </span>
                                </div>
                            </div>
                        </div>

                        <div class="p-7 flex-1 flex flex-col justify-between space-y-6">
                            <div class="space-y-3">
                                <h2 class="text-xl font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors leading-snug">
                                    Usulan &amp; Pelacakan E-Musrenbang
                                </h2>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    Portal perencanaan pembangunan berjenjang dari tingkat Pekon/Kelurahan hingga Kecamatan untuk pengajuan usulan prioritas serta pelacakan status tiket RKPD secara transparan.
                                </p>
                                <ul class="pt-1 space-y-2 text-xs text-slate-600">
                                    <li class="flex items-center gap-2">
                                        <CheckCircle2 class="w-4 h-4 text-[#006c3a] shrink-0" />
                                        <span>Terhubung dengan data resmi 9 Kecamatan &amp; Pekon/Kelurahan</span>
                                    </li>
                                    <li class="flex items-center gap-2">
                                        <ShieldCheck class="w-4 h-4 text-[#006c3a] shrink-0" />
                                        <span>Pelacakan progres verifikasi usulan secara real-time</span>
                                    </li>
                                </ul>
                            </div>

                            <div class="pt-4 border-t border-slate-100 flex items-center justify-between gap-3">
                                <span class="text-xs font-mono text-slate-400">/e-musrenbang</span>
                                <span class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-[#024425] group-hover:bg-[#006c3a] text-white text-xs font-bold shadow-xs transition-colors">
                                    <span>Buka E-Musrenbang</span>
                                    <ArrowRight class="w-3.5 h-3.5 group-hover:translate-x-0.5 transition-transform" />
                                </span>
                            </div>
                        </div>
                    </Link>

                    <!-- SHORTCUT 2: PPID KABUPATEN PRINGSEWU -->
                    <a
                        href="https://ppid.pringsewukab.go.id/"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="group relative bg-white rounded-2xl border border-slate-200/90 shadow-xs hover:shadow-xl hover:shadow-amber-900/5 hover:border-amber-400/60 hover:-translate-y-1 transition-all duration-300 flex flex-col overflow-hidden"
                    >
                        <div class="relative px-7 pt-8 pb-7 bg-gradient-to-br from-amber-50/70 via-white to-emerald-50/50 border-b border-amber-100/80 flex flex-col items-center justify-center min-h-[176px]">
                            <div
                                class="absolute top-0 right-0 w-36 h-36 bg-amber-200/20 rounded-full blur-2xl pointer-events-none"
                                aria-hidden="true"
                            />
                            <span class="inline-flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase text-amber-800 bg-white/90 border border-amber-200/80 px-3 py-1 rounded-full mb-5 shadow-2xs">
                                <FileSearch class="w-3.5 h-3.5 text-amber-600" />
                                Keterbukaan Informasi Publik
                            </span>
                            <div class="flex items-center gap-4 bg-white/95 px-6 py-3.5 rounded-xl border border-amber-100/90 shadow-2xs group-hover:scale-[1.03] transition-transform duration-300">
                                <img
                                    src="/images/logo_pringsewu.png"
                                    alt="Logo Resmi PPID Kabupaten Pringsewu"
                                    class="h-14 w-auto object-contain shrink-0"
                                />
                                <div class="text-left">
                                    <span class="block text-lg font-extrabold tracking-tight text-[#024425] leading-none">
                                        PPID Utama
                                    </span>
                                    <span class="block text-[11px] font-semibold text-amber-700 mt-1">
                                        Kabupaten Pringsewu
                                    </span>
                                </div>
                            </div>
                        </div>

                        <div class="p-7 flex-1 flex flex-col justify-between space-y-6">
                            <div class="space-y-3">
                                <h2 class="text-xl font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors leading-snug">
                                    Portal PPID Kabupaten Pringsewu
                                </h2>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    Pejabat Pengelola Informasi dan Dokumentasi (PPID) Kabupaten Pringsewu untuk pengajuan permohonan data, dokumen resmi, serta keberatan informasi publik sesuai UU KIP.
                                </p>
                                <ul class="pt-1 space-y-2 text-xs text-slate-600">
                                    <li class="flex items-center gap-2">
                                        <CheckCircle2 class="w-4 h-4 text-[#006c3a] shrink-0" />
                                        <span>Hotline Layanan PPID: <strong>0729 7330063</strong></span>
                                    </li>
                                    <li class="flex items-center gap-2">
                                        <ShieldCheck class="w-4 h-4 text-[#006c3a] shrink-0" />
                                        <span>Email resmi: <strong>ppid@pringsewukab.go.id</strong></span>
                                    </li>
                                </ul>
                            </div>

                            <div class="pt-4 border-t border-slate-100 flex items-center justify-between gap-3">
                                <span class="text-xs font-mono text-slate-400">ppid.pringsewukab.go.id</span>
                                <span class="nav-gloss inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-[#024425] group-hover:bg-[#006c3a] text-white text-xs font-bold shadow-xs transition-colors">
                                    <span>Kunjungi Portal PPID</span>
                                    <ExternalLink class="w-3.5 h-3.5" />
                                </span>
                            </div>
                        </div>
                    </a>
                </div>
            </div>
        </main>

        <!-- AUTO-OPEN POPUP INFOGRAFIS ALUR PERMOHONAN INFORMASI PUBLIK (CUSTOMIZABLE VIA CMS) -->
        <Teleport to="body">
            <Transition
                enter-active-class="transition ease-out duration-250"
                enter-from-class="opacity-0"
                enter-to-class="opacity-100"
                leave-active-class="transition ease-in duration-180"
                leave-from-class="opacity-100"
                leave-to-class="opacity-0"
            >
                <div
                    v-if="isPopupOpen && props.popup?.image_path"
                    class="fixed inset-0 z-[110] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-3 sm:p-5"
                    role="dialog"
                    aria-modal="true"
                    :aria-label="props.popup.title"
                    @click.self="isPopupOpen = false"
                >
                    <div class="bg-white rounded-2xl border border-slate-200 shadow-2xl w-full max-w-3xl max-h-[92vh] overflow-hidden flex flex-col">
                        <!-- Header Tapis Gajah -->
                        <div class="relative px-5 py-3.5 bg-[#024425] text-white overflow-hidden shrink-0">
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
                                    <h3 class="text-sm sm:text-base font-extrabold truncate">
                                        {{ props.popup.title || 'Alur Permohonan Informasi Publik' }}
                                    </h3>
                                    <p v-if="props.popup.subtitle" class="text-[11px] text-emerald-200 truncate">
                                        {{ props.popup.subtitle }}
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    aria-label="Tutup popup"
                                    class="p-1.5 rounded-lg bg-black/30 hover:bg-black/50 text-white transition-colors cursor-pointer shrink-0"
                                    @click="isPopupOpen = false"
                                >
                                    <X class="w-4 h-4" />
                                </button>
                            </div>
                        </div>

                        <!-- Popup Image Body -->
                        <div class="flex-1 overflow-y-auto bg-slate-50 p-2 sm:p-3 flex items-center justify-center">
                            <a
                                v-if="props.popup.link_url"
                                :href="props.popup.link_url"
                                :target="props.popup.link_url.startsWith('http') ? '_blank' : undefined"
                                :rel="props.popup.link_url.startsWith('http') ? 'noopener noreferrer' : undefined"
                                class="block w-full"
                            >
                                <img
                                    :src="props.popup.image_path"
                                    :alt="props.popup.title || 'Infografis Alur Permohonan Informasi Publik'"
                                    class="w-full h-auto max-h-[72vh] object-contain mx-auto rounded-lg shadow-xs"
                                />
                            </a>
                            <img
                                v-else
                                :src="props.popup.image_path"
                                :alt="props.popup.title || 'Infografis Alur Permohonan Informasi Publik'"
                                class="w-full h-auto max-h-[72vh] object-contain mx-auto rounded-lg shadow-xs"
                            />
                        </div>

                        <!-- Footer Actions -->
                        <div class="px-5 py-3 bg-white border-t border-slate-100 flex flex-wrap items-center justify-between gap-3 shrink-0">
                            <a
                                href="https://ppid.pringsewukab.go.id/"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="inline-flex items-center gap-1.5 text-xs font-bold text-[#006c3a] hover:text-[#024425] transition-colors"
                            >
                                <span>Ajukan via Portal PPID</span>
                                <ExternalLink class="w-3.5 h-3.5" />
                            </a>
                            <button
                                type="button"
                                class="px-4 py-2 rounded-xl bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors cursor-pointer"
                                @click="isPopupOpen = false"
                            >
                                Mengerti &amp; Tutup
                            </button>
                        </div>
                    </div>
                </div>
            </Transition>
        </Teleport>
    </PublicLayout>
</template>

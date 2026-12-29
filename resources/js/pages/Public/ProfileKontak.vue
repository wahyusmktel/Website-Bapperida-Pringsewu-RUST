<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    MapPin,
    Phone,
    Mail,
    Clock,
    ChevronRight,
    FileText,
    ExternalLink,
} from 'lucide-vue-next';

interface ContactSettingData {
    id: string;
    hero_title: string;
    hero_subtitle: string;
    office_address: string;
    office_hours: string;
    office_phone: string;
    call_center: string;
    office_email: string;
    website_url: string;
    instagram_handle: string;
    instagram_url: string;
    instagram_desc: string;
    youtube_handle: string;
    youtube_url: string;
    youtube_desc: string;
    maps_embed_url: string;
    maps_direct_url: string;
    lapor_url: string;
}

interface Props {
    contact: ContactSettingData;
}

defineProps<Props>();
</script>

<template>
    <Head>
        <title>Kontak &amp; Media Sosial - BAPPERIDA Kabupaten Pringsewu</title>
        <meta name="description" :content="contact.hero_subtitle" />
    </Head>

    <PublicLayout title="Kontak Kami">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="text-slate-400">Profil</span>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Kontak Kami</span>
                </nav>
            </div>
        </div>

        <!-- Editorial Header Banner (Soft Light Putih + Motif Tapis Lampung) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-14">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-3">
                <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                    Layanan Informasi &amp; Saluran Komunikasi Publik
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    {{ contact.hero_title }}
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    {{ contact.hero_subtitle }}
                </p>
            </div>
        </section>

        <!-- Main Content (Menggunakan Border Radius Lembut rounded-3xl / rounded-2xl sesuai permintaan) -->
        <main class="py-12 sm:py-16 bg-slate-50/60">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-16">
                <!-- 1. SECTION: MEDIA SOSIAL RESMI BAPPERIDA -->
                <section class="space-y-6">
                    <div class="text-center max-w-2xl mx-auto space-y-2">
                        <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-widest block">
                            Saluran Informasi Digital
                        </span>
                        <h2 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight">
                            Media Sosial Resmi BAPPERIDA
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600">
                            Ikuti publikasi visual dan dokumentasi video inovasi perencanaan pembangunan Kabupaten Pringsewu.
                        </p>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 gap-8 max-w-5xl mx-auto">
                        <!-- Instagram Card -->
                        <div class="rounded-3xl bg-white border border-slate-200/90 shadow-lg hover:shadow-xl hover:border-pink-300 transition-all p-8 flex flex-col justify-between space-y-6 relative overflow-hidden group">
                            <div class="absolute -top-12 -right-12 w-40 h-40 bg-gradient-to-br from-pink-500/10 to-amber-500/10 rounded-full blur-2xl pointer-events-none" />

                            <div class="space-y-5 relative z-10">
                                <div class="flex items-center gap-3.5">
                                    <div class="w-14 h-14 rounded-2xl bg-gradient-to-tr from-amber-500 via-pink-500 to-purple-600 text-white flex items-center justify-center shadow-md shadow-pink-500/20 shrink-0">
                                        <svg class="w-7 h-7" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                            <rect width="20" height="20" x="2" y="2" rx="5" ry="5" />
                                            <path d="M16 11.37A4 4 0 1 1 12.63 8 4 4 0 0 1 16 11.37z" />
                                            <line x1="17.5" x2="17.51" y1="6.5" y2="6.5" />
                                        </svg>
                                    </div>
                                    <div>
                                        <span class="text-[10px] font-bold px-2.5 py-0.5 rounded-full bg-pink-50 text-pink-700 uppercase tracking-wider">
                                            Instagram Resmi
                                        </span>
                                        <h3 class="text-xl sm:text-2xl font-extrabold text-slate-900 leading-tight mt-1">
                                            {{ contact.instagram_handle }}
                                        </h3>
                                    </div>
                                </div>

                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                    {{ contact.instagram_desc }}
                                </p>
                            </div>

                            <div class="pt-4 border-t border-slate-100 relative z-10">
                                <a
                                    :href="contact.instagram_url"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="w-full py-3 px-5 rounded-2xl bg-gradient-to-r from-pink-600 via-purple-600 to-indigo-600 hover:opacity-95 text-white font-bold text-xs sm:text-sm flex items-center justify-center gap-2 shadow-sm shadow-pink-600/20 transition-transform active:scale-[0.99]"
                                >
                                    <span>Kunjungi Instagram {{ contact.instagram_handle }}</span>
                                    <ExternalLink class="w-4 h-4" />
                                </a>
                            </div>
                        </div>

                        <!-- YouTube Card -->
                        <div class="rounded-3xl bg-white border border-slate-200/90 shadow-lg hover:shadow-xl hover:border-red-300 transition-all p-8 flex flex-col justify-between space-y-6 relative overflow-hidden group">
                            <div class="absolute -top-12 -right-12 w-40 h-40 bg-red-500/10 rounded-full blur-2xl pointer-events-none" />

                            <div class="space-y-5 relative z-10">
                                <div class="flex items-center gap-3.5">
                                    <div class="w-14 h-14 rounded-2xl bg-[#FF0000] text-white flex items-center justify-center shadow-md shadow-red-600/20 shrink-0">
                                        <svg class="w-7 h-7" viewBox="0 0 24 24" fill="currentColor">
                                            <path d="M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814zM9.545 15.568V8.432L15.818 12l-6.273 3.568z" />
                                        </svg>
                                    </div>
                                    <div>
                                        <span class="text-[10px] font-bold px-2.5 py-0.5 rounded-full bg-red-50 text-red-700 uppercase tracking-wider">
                                            YouTube Channel
                                        </span>
                                        <h3 class="text-xl sm:text-2xl font-extrabold text-slate-900 leading-tight mt-1">
                                            {{ contact.youtube_handle }}
                                        </h3>
                                    </div>
                                </div>

                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                    {{ contact.youtube_desc }}
                                </p>
                            </div>

                            <div class="pt-4 border-t border-slate-100 relative z-10">
                                <a
                                    :href="contact.youtube_url"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="w-full py-3 px-5 rounded-2xl bg-[#FF0000] hover:bg-[#CC0000] text-white font-bold text-xs sm:text-sm flex items-center justify-center gap-2 shadow-sm shadow-red-600/20 transition-transform active:scale-[0.99]"
                                >
                                    <span>Tonton di YouTube {{ contact.youtube_handle }}</span>
                                    <ExternalLink class="w-4 h-4" />
                                </a>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- 2. SECTION: ALAMAT KANTOR & LAYANAN PUBLIK ONLINE -->
                <section class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start pt-8 border-t border-slate-200">
                    <!-- Detail Kontak Kantor -->
                    <div class="lg:col-span-6">
                        <div class="p-6 sm:p-8 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-6">
                            <h3 class="text-base font-extrabold text-[#024425]">Alamat &amp; Jam Pelayanan Kantor</h3>

                            <div class="flex items-start gap-4">
                                <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-[#006c3a] flex items-center justify-center shrink-0">
                                    <MapPin class="w-5 h-5" />
                                </div>
                                <div class="space-y-1">
                                    <h4 class="text-xs font-bold text-slate-900 uppercase">Kantor Pusat</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed whitespace-pre-line">
                                        {{ contact.office_address }}
                                    </p>
                                </div>
                            </div>

                            <div class="flex items-start gap-4">
                                <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-[#006c3a] flex items-center justify-center shrink-0">
                                    <Clock class="w-5 h-5" />
                                </div>
                                <div class="space-y-1">
                                    <h4 class="text-xs font-bold text-slate-900 uppercase">Jam Pelayanan Kantor</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed whitespace-pre-line">
                                        {{ contact.office_hours }}
                                    </p>
                                </div>
                            </div>

                            <div class="flex items-start gap-4">
                                <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-[#006c3a] flex items-center justify-center shrink-0">
                                    <Phone class="w-5 h-5" />
                                </div>
                                <div class="space-y-1">
                                    <h4 class="text-xs font-bold text-slate-900 uppercase">Telepon Pelayanan</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">
                                        Telepon: {{ contact.office_phone }}<br />
                                        <span v-if="contact.call_center">Call Center Pemkab Pringsewu: {{ contact.call_center }}</span>
                                    </p>
                                </div>
                            </div>

                            <div class="flex items-start gap-4">
                                <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-[#006c3a] flex items-center justify-center shrink-0">
                                    <Mail class="w-5 h-5" />
                                </div>
                                <div class="space-y-1">
                                    <h4 class="text-xs font-bold text-slate-900 uppercase">Email &amp; Website Resmi</h4>
                                    <p class="text-xs text-slate-600 leading-relaxed">
                                        Email:
                                        <a :href="`mailto:${contact.office_email}`" class="text-[#006c3a] font-semibold hover:underline">
                                            {{ contact.office_email }}
                                        </a>
                                        <br />
                                        Website Resmi:
                                        <a :href="contact.website_url" target="_blank" rel="noopener noreferrer" class="text-[#006c3a] font-semibold hover:underline">
                                            {{ contact.website_url.replace(/^https?:\/\//, '') }}
                                        </a>
                                    </p>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Saluran Layanan Online & Aspirasi -->
                    <div class="lg:col-span-6">
                        <div class="relative overflow-hidden p-6 sm:p-8 rounded-3xl bg-[#024425] text-white shadow-xl space-y-6">
                            <img
                                src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                                alt=""
                                class="absolute inset-0 w-full h-full object-cover opacity-20 pointer-events-none"
                                aria-hidden="true"
                            />
                            <div class="absolute inset-0 bg-gradient-to-br from-[#024425]/95 via-[#024425]/88 to-[#006c3a]/75 pointer-events-none" />

                            <div class="relative z-10 space-y-6">
                                <div class="space-y-2">
                                    <span class="text-xs font-bold uppercase tracking-wider text-emerald-300">Layanan Publik Online</span>
                                    <h3 class="text-xl sm:text-2xl font-extrabold">Permohonan Data &amp; Aspirasi Publik</h3>
                                    <p class="text-xs text-emerald-100/85 leading-relaxed">
                                        Masyarakat, akademisi peneliti, mahasiswa, dan pemangku kepentingan dapat mengajukan permohonan data perencanaan dan menyampaikan aspirasi secara daring tanpa antre.
                                    </p>
                                </div>

                                <div class="space-y-3 pt-1">
                                    <Link
                                        href="/e-musrenbang"
                                        class="flex items-center justify-between p-4 rounded-2xl bg-white/10 hover:bg-white/20 border border-white/15 transition-colors group"
                                    >
                                        <div class="flex items-center gap-3">
                                            <FileText class="w-5 h-5 text-emerald-300 shrink-0" />
                                            <div>
                                                <div class="text-xs font-bold text-white">Portal E-Musrenbang &amp; Aspirasi Pembangunan</div>
                                                <div class="text-[11px] text-emerald-200">Layanan Perencanaan Partisipatif BAPPERIDA</div>
                                            </div>
                                        </div>
                                        <ChevronRight class="w-4 h-4 text-white/60 group-hover:translate-x-0.5 transition-transform shrink-0" />
                                    </Link>

                                    <a
                                        :href="contact.lapor_url"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="flex items-center justify-between p-4 rounded-2xl bg-white/10 hover:bg-white/20 border border-white/15 transition-colors group"
                                    >
                                        <div class="flex items-center gap-3">
                                            <ExternalLink class="w-5 h-5 text-emerald-300 shrink-0" />
                                            <div>
                                                <div class="text-xs font-bold text-white">Saluran Pengaduan SPAN-LAPOR!</div>
                                                <div class="text-[11px] text-emerald-200">Kanal aspirasi resmi terintegrasi nasional</div>
                                            </div>
                                        </div>
                                        <ChevronRight class="w-4 h-4 text-white/60 group-hover:translate-x-0.5 transition-transform shrink-0" />
                                    </a>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- 3. SECTION: PETA LOKASI KANTOR (GOOGLE MAPS EMBED) -->
                <section class="space-y-6 pt-8 border-t border-slate-200">
                    <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4">
                        <div>
                            <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-widest block">
                                Peta Lokasi Kantor
                            </span>
                            <h2 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight mt-1">
                                Denah &amp; Navigasi BAPPERIDA Pringsewu
                            </h2>
                            <p class="text-xs sm:text-sm text-slate-600 mt-1">
                                Kompleks Perkantoran Pemerintah Kabupaten Pringsewu, Jl. Dr. Sugiri Syarief, MPH, Pagelaran, Lampung.
                            </p>
                        </div>

                        <a
                            :href="contact.maps_direct_url"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="nav-gloss inline-flex items-center gap-2 px-5 py-2.5 rounded-2xl bg-[#024425] hover:bg-[#006c3a] text-white font-bold text-xs sm:text-sm shadow-sm transition-all shrink-0"
                        >
                            <MapPin class="w-4 h-4 text-amber-300" />
                            <span>Buka di Google Maps Langsung</span>
                            <ExternalLink class="w-3.5 h-3.5 opacity-80" />
                        </a>
                    </div>

                    <div class="rounded-3xl overflow-hidden bg-white border border-slate-200/90 shadow-lg p-2">
                        <iframe
                            :src="contact.maps_embed_url"
                            width="100%"
                            height="420"
                            style="border:0;"
                            allowfullscreen="true"
                            loading="lazy"
                            referrerpolicy="no-referrer-when-downgrade"
                            title="Lokasi Kantor BAPPERIDA Kabupaten Pringsewu"
                            class="rounded-2xl w-full"
                        />
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>

<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    CheckCircle2,
    Sprout,
    Lock,
    HeartHandshake,
    TrendingUp,
    Award,
    Sun,
    Users,
    Briefcase,
    Building2,
} from 'lucide-vue-next';

interface PillarOrMissionItem {
    number: string;
    title: string;
    desc: string;
}

interface VisionMissionData {
    id: string;
    period_label: string;
    hero_title: string;
    hero_subtitle: string;
    vision_headline: string;
    vision_acronym: string;
    vision_description: string;
    vision_pillars: PillarOrMissionItem[];
    mission_title: string;
    mission_period: string;
    mission_intro: string;
    missions: PillarOrMissionItem[];
    cta_title: string;
    cta_description: string;
}

interface Props {
    visionMission: VisionMissionData;
}

defineProps<Props>();

const pillarIcons = [Sprout, Lock, HeartHandshake, TrendingUp, Award, Sun];
const missionIcons = [Users, TrendingUp, Briefcase, Sprout, Building2];
</script>

<template>
    <Head>
        <title>Visi dan Misi - Kabupaten Pringsewu &amp; BAPPERIDA</title>
        <meta name="description" :content="visionMission.hero_subtitle" />
        <meta property="og:title" content="Visi & Misi Kabupaten Pringsewu - BAPPERIDA" />
        <meta property="og:description" :content="visionMission.hero_subtitle" />
    </Head>

    <PublicLayout title="Visi & Misi">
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
                    <span class="font-bold text-[#024425]" aria-current="page">Visi dan Misi</span>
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
                    {{ visionMission.period_label }}
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    {{ visionMission.hero_title }}
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    {{ visionMission.hero_subtitle }}
                </p>
            </div>
        </section>

        <!-- Main Content -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-16">
                <!-- BAGIAN 1: VISI DAERAH -->
                <section class="space-y-10">
                    <!-- Card Utama Visi -->
                    <div class="relative overflow-hidden rounded-lg bg-[#024425] p-8 sm:p-12 text-white shadow-sm text-center max-w-4xl mx-auto space-y-3.5 border border-emerald-950/30">
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-20 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="absolute inset-0 bg-gradient-to-br from-[#024425]/95 via-[#024425]/85 to-[#006c3a]/75 pointer-events-none" aria-hidden="true" />

                        <div class="relative z-10 space-y-3.5">
                            <span class="inline-block text-[11px] sm:text-xs font-extrabold uppercase tracking-[0.22em] text-amber-300">
                                Visi Daerah Kabupaten Pringsewu
                            </span>
                            <blockquote class="text-3xl sm:text-5xl font-extrabold tracking-tight text-white leading-tight">
                                “{{ visionMission.vision_headline }}”
                            </blockquote>
                            <p class="text-sm sm:text-base font-semibold text-emerald-200 tracking-wide">
                                ({{ visionMission.vision_acronym }})
                            </p>
                            <p class="text-xs sm:text-sm text-emerald-50/85 max-w-2xl mx-auto leading-relaxed pt-1">
                                {{ visionMission.vision_description }}
                            </p>
                        </div>
                    </div>

                    <!-- 6 Pilar Akronim "PRINGSEWU MAKMUR" -->
                    <div v-if="visionMission.vision_pillars.length > 0" class="space-y-6">
                        <div class="text-center max-w-2xl mx-auto space-y-1.5">
                            <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em]">Penjabaran Nilai</span>
                            <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                                {{ visionMission.vision_pillars.length }} Pilar Pokok “{{ visionMission.vision_headline }}”
                            </h2>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Makna mendalam dari setiap huruf pembentuk visi pembangunan daerah Kabupaten Pringsewu.
                            </p>
                        </div>

                        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                            <div
                                v-for="(pillar, idx) in visionMission.vision_pillars"
                                :key="idx"
                                class="p-5 sm:p-6 rounded-md bg-white border border-slate-200/90 shadow-2xs hover:border-[#006c3a] hover:shadow-sm transition-all flex flex-col justify-between space-y-3 border-t-2 border-t-[#024425]"
                            >
                                <div class="space-y-3">
                                    <div class="flex items-center justify-between gap-2">
                                        <div class="flex items-center gap-2.5">
                                            <span class="w-8 h-8 rounded-sm bg-emerald-50 text-[#024425] font-extrabold text-xs flex items-center justify-center border border-emerald-200 tabular-nums">
                                                {{ pillar.number }}
                                            </span>
                                            <h3 class="text-sm sm:text-base font-extrabold tracking-wide text-[#024425]">
                                                {{ pillar.title }}
                                            </h3>
                                        </div>
                                        <div class="w-8 h-8 rounded-sm bg-slate-50 border border-slate-100 text-[#006c3a] flex items-center justify-center shrink-0">
                                            <component :is="pillarIcons[idx % pillarIcons.length]" class="w-4 h-4" />
                                        </div>
                                    </div>
                                    <p class="text-xs text-slate-600 leading-relaxed">
                                        {{ pillar.desc }}
                                    </p>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- BAGIAN 2: MISI DAERAH PERIODE 2025-2029 -->
                <section v-if="visionMission.missions.length > 0" class="space-y-8 pt-10 border-t border-slate-200">
                    <div class="text-center max-w-3xl mx-auto space-y-2">
                        <span class="text-xs font-extrabold uppercase tracking-[0.18em] text-[#006c3a]">
                            Misi Daerah • {{ visionMission.mission_period }}
                        </span>
                        <h2 class="text-xl sm:text-3xl font-extrabold text-[#024425] leading-tight">
                            {{ visionMission.mission_title }}
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600 max-w-2xl mx-auto leading-relaxed">
                            {{ visionMission.mission_intro }}
                        </p>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
                        <div
                            v-for="(m, idx) in visionMission.missions"
                            :key="idx"
                            class="p-6 rounded-md bg-white border border-slate-200/90 shadow-2xs hover:border-[#006c3a] hover:shadow-sm transition-all flex flex-col justify-between space-y-4"
                        >
                            <div class="space-y-3.5">
                                <div class="flex items-center justify-between">
                                    <span class="w-9 h-9 rounded-sm bg-[#024425] text-white font-extrabold text-xs flex items-center justify-center tabular-nums">
                                        {{ m.number }}
                                    </span>
                                    <div class="w-8 h-8 rounded-sm bg-emerald-50 border border-emerald-100 text-[#006c3a] flex items-center justify-center">
                                        <component :is="missionIcons[idx % missionIcons.length]" class="w-4 h-4" />
                                    </div>
                                </div>
                                <h3 class="text-sm sm:text-base font-extrabold text-slate-900 leading-snug">
                                    {{ m.title }}
                                </h3>
                                <p class="text-xs text-slate-600 leading-relaxed">
                                    {{ m.desc }}
                                </p>
                            </div>

                            <div class="pt-3 border-t border-slate-100 flex items-center gap-1.5 text-[11px] text-[#006c3a] font-semibold">
                                <CheckCircle2 class="w-3.5 h-3.5 shrink-0" />
                                <span>Prioritas Pembangunan {{ visionMission.mission_period.replace('Periode Tahun ', '') }}</span>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- BAGIAN 3: BANNER PENUTUP JEJAMA SECANCANAN -->
                <section class="relative overflow-hidden rounded-lg bg-[#024425] text-white p-7 sm:p-10 shadow-sm border border-emerald-950/30">
                    <img
                        src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                        alt=""
                        class="absolute inset-0 w-full h-full object-cover object-center opacity-20 pointer-events-none"
                        aria-hidden="true"
                    />
                    <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/95 via-[#024425]/85 to-[#006c3a]/70 pointer-events-none" aria-hidden="true" />

                    <div class="relative z-10 max-w-3xl space-y-3">
                        <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-emerald-300">
                            Identitas Daerah Jejama Secancanan
                        </span>
                        <h3 class="text-xl sm:text-2xl font-extrabold text-white">
                            {{ visionMission.cta_title }}
                        </h3>
                        <p class="text-xs sm:text-sm text-emerald-50/90 leading-relaxed">
                            {{ visionMission.cta_description }}
                        </p>
                        <div class="pt-2 flex flex-wrap gap-3">
                            <Link
                                href="/profil/bapperida"
                                class="nav-gloss px-4 py-2.5 rounded-md bg-white text-[#024425] hover:bg-emerald-50 text-xs font-extrabold transition-colors inline-flex items-center gap-1.5"
                            >
                                <span>Mengenal Profil BAPPERIDA</span>
                                <ChevronRight class="w-3.5 h-3.5" />
                            </Link>
                            <Link
                                href="/capaian-pembangunan"
                                class="px-4 py-2.5 rounded-md bg-white/10 hover:bg-white/20 text-white text-xs font-bold border border-white/25 transition-colors inline-flex items-center gap-1.5"
                            >
                                <span>Lihat Capaian Pembangunan Daerah</span>
                            </Link>
                        </div>
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>

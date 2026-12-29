<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    Sparkles,
    CheckCircle2,
    Building2,
    ShieldCheck,
    ChevronRight,
    Target,
    Layers,
    FileText,
    PhoneCall,
    Users,
} from 'lucide-vue-next';

interface LegalBasicItem {
    code: string;
    title: string;
}

interface ScopePointItem {
    number: string;
    title: string;
    desc: string;
}

interface AgencyProfileData {
    id: string;
    hero_badge: string;
    hero_title: string;
    hero_subtitle: string;
    slogan: string;
    motto_label: string;
    motto_description: string;
    history_label: string;
    history_title: string;
    history_body: string;
    official_name: string;
    agency_type: string;
    latest_regulation: string;
    core_focus: string;
    office_address: string;
    main_commitment: string;
    legal_basics: LegalBasicItem[];
    scope_points: ScopePointItem[];
}

interface Props {
    profile: AgencyProfileData;
}

defineProps<Props>();

const otherProfileLinks = [
    { name: 'Visi & Misi', href: '/profil/visi-misi', icon: Target },
    { name: 'Struktur Organisasi', href: '/profil/struktur-organisasi', icon: Layers },
    { name: 'Tupoksi', href: '/profil/tupoksi', icon: ShieldCheck },
    { name: 'Profil Pejabat', href: '/profil/pejabat', icon: Users },
    { name: 'Statistik Pegawai', href: '/profil/statistik-pegawai', icon: FileText },
    { name: 'Kontak Kami', href: '/profil/kontak', icon: PhoneCall },
];
</script>

<template>
    <Head>
        <title>Profil BAPPERIDA - Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu</title>
        <meta
            name="description"
            :content="profile.hero_subtitle"
        />
        <meta property="og:title" content="Profil BAPPERIDA Kabupaten Pringsewu" />
        <meta property="og:description" :content="profile.hero_subtitle" />
        <meta property="og:type" content="website" />
    </Head>

    <PublicLayout title="Profil BAPPERIDA">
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
                    <span class="font-bold text-[#024425]" aria-current="page">Profil BAPPERIDA</span>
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
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-4">
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    {{ profile.hero_title }}
                </h1>

                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    {{ profile.hero_subtitle }}
                </p>

                <!-- Slogan Editorial (Tanpa Label & Kotak) -->
                <p class="pt-1 text-sm sm:text-base font-semibold italic text-[#006c3a]">
                    "{{ profile.slogan }}"
                </p>
            </div>
        </section>

        <!-- Main Content -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-14">
                <!-- Motto & Komitmen Pengabdian Banner -->
                <section class="relative overflow-hidden rounded-lg bg-[#024425] p-7 sm:p-10 text-white shadow-sm border border-emerald-950/30">
                    <img
                        src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                        alt=""
                        class="absolute inset-0 w-full h-full object-cover object-center opacity-20 pointer-events-none"
                        aria-hidden="true"
                    />
                    <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/95 via-[#024425]/85 to-[#006c3a]/70 pointer-events-none" aria-hidden="true" />

                    <div class="relative z-10 max-w-3xl space-y-3.5">
                        <blockquote class="text-xl sm:text-3xl font-extrabold tracking-tight text-white leading-snug">
                            "{{ profile.slogan }}"
                        </blockquote>
                        <p class="text-xs sm:text-sm text-emerald-50/90 leading-relaxed pt-1">
                            {{ profile.motto_description }}
                        </p>
                    </div>
                </section>

                <!-- Sejarah & Transformasi Kelembagaan + Identitas Lembaga -->
                <section class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                    <!-- Kiri: Sejarah & Dasar Hukum -->
                    <div class="lg:col-span-7 space-y-6">
                        <div class="space-y-1.5">
                            <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em] block">
                                {{ profile.history_label }}
                            </span>
                            <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                                {{ profile.history_title }}
                            </h2>
                        </div>

                        <div
                            class="prose prose-sm max-w-none text-xs sm:text-sm text-slate-700 leading-relaxed space-y-4 text-justify"
                            v-html="profile.history_body"
                        />

                        <!-- Dasar Hukum Pembentukan & Penyelenggaraan -->
                        <div v-if="profile.legal_basics.length > 0" class="pt-2 space-y-3">
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Dasar Hukum Pembentukan &amp; Penyelenggaraan
                            </h3>
                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                <div
                                    v-for="(law, idx) in profile.legal_basics"
                                    :key="idx"
                                    class="p-4 rounded-md bg-white border border-slate-200/90 shadow-2xs hover:border-[#006c3a] transition-colors border-l-3 border-l-[#024425]"
                                >
                                    <div class="text-xs font-extrabold text-[#024425]">{{ law.code }}</div>
                                    <div class="text-[11px] sm:text-xs text-slate-600 leading-relaxed mt-1">{{ law.title }}</div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Kanan: Kartu Identitas Lembaga -->
                    <div class="lg:col-span-5">
                        <div class="rounded-lg bg-white border border-slate-200/90 p-6 sm:p-7 shadow-2xs space-y-5 border-t-3 border-t-[#024425]">
                            <div class="flex items-center gap-3 pb-2 border-b border-slate-100">
                                <div class="w-10 h-10 rounded-md bg-emerald-50 border border-emerald-200 text-[#024425] flex items-center justify-center shrink-0">
                                    <Building2 class="w-5 h-5 text-[#006c3a]" />
                                </div>
                                <div>
                                    <h3 class="text-sm font-extrabold text-[#024425]">Identitas Lembaga</h3>
                                    <p class="text-[11px] text-slate-500">Pemerintah Kabupaten Pringsewu</p>
                                </div>
                            </div>

                            <div class="divide-y divide-slate-100 text-xs">
                                <div class="py-2.5 flex justify-between gap-4">
                                    <span class="text-slate-500 shrink-0">Nama Resmi</span>
                                    <span class="font-bold text-slate-900 text-right">{{ profile.official_name }}</span>
                                </div>
                                <div class="py-2.5 flex justify-between gap-4">
                                    <span class="text-slate-500 shrink-0">Tipe Lembaga</span>
                                    <span class="font-bold text-slate-900 text-right">{{ profile.agency_type }}</span>
                                </div>
                                <div class="py-2.5 flex justify-between gap-4">
                                    <span class="text-slate-500 shrink-0">Regulasi Terkini</span>
                                    <span class="font-extrabold text-[#006c3a] text-right">{{ profile.latest_regulation }}</span>
                                </div>
                                <div class="py-2.5 flex justify-between gap-4">
                                    <span class="text-slate-500 shrink-0">Fokus Fungsi</span>
                                    <span class="font-bold text-slate-900 text-right">{{ profile.core_focus }}</span>
                                </div>
                                <div class="py-2.5 flex justify-between gap-4">
                                    <span class="text-slate-500 shrink-0">Alamat Kantor</span>
                                    <span class="font-bold text-slate-900 text-right">{{ profile.office_address }}</span>
                                </div>
                            </div>

                            <div class="p-4 rounded-md bg-emerald-50/70 border border-emerald-200/80 text-xs text-[#024425] leading-relaxed">
                                <strong>Komitmen Utama:</strong> {{ profile.main_commitment }}
                            </div>
                        </div>
                    </div>
                </section>

                <!-- 7 Ruang Lingkup Utama BAPPERIDA -->
                <section v-if="profile.scope_points.length > 0" class="space-y-6 pt-2">
                    <div class="text-center max-w-2xl mx-auto space-y-1.5">
                        <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em]">Amanat Regulasi</span>
                        <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                            {{ profile.scope_points.length }} Ruang Lingkup Utama BAPPERIDA
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600">
                            Mandat resmi tugas dan wewenang yang diampu BAPPERIDA Kabupaten Pringsewu dalam menyelenggarakan tata kelola pembangunan daerah.
                        </p>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                        <div
                            v-for="(scope, idx) in profile.scope_points"
                            :key="idx"
                            class="group p-5 rounded-md bg-white border border-slate-200/90 shadow-2xs hover:border-[#006c3a] hover:shadow-sm transition-all flex flex-col justify-between"
                        >
                            <div class="space-y-3">
                                <div class="flex items-center justify-between">
                                    <span class="text-2xl font-extrabold text-[#024425]/25 group-hover:text-[#006c3a] transition-colors tabular-nums">
                                        {{ scope.number }}
                                    </span>
                                    <div class="w-8 h-8 rounded-sm bg-emerald-50 border border-emerald-100 text-[#006c3a] flex items-center justify-center">
                                        <CheckCircle2 class="w-4 h-4" />
                                    </div>
                                </div>
                                <h3 class="text-sm font-extrabold text-slate-900 group-hover:text-[#024425] transition-colors">
                                    {{ scope.title }}
                                </h3>
                                <p class="text-xs text-slate-600 leading-relaxed">
                                    {{ scope.desc }}
                                </p>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- Tautan Cepat Informasi Profil Lainnya -->
                <section class="pt-8 border-t border-slate-200">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-slate-500 mb-4 text-center">
                        Informasi Profil Lainnya
                    </h3>
                    <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
                        <Link
                            v-for="item in otherProfileLinks"
                            :key="item.href"
                            :href="item.href"
                            class="p-3.5 rounded-md bg-white border border-slate-200 hover:border-[#006c3a] hover:bg-emerald-50/50 text-center transition-all group"
                        >
                            <component :is="item.icon" class="w-5 h-5 text-[#006c3a] group-hover:text-[#024425] mx-auto mb-1.5" />
                            <span class="text-xs font-bold text-slate-800 group-hover:text-[#024425]">{{ item.name }}</span>
                        </Link>
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>

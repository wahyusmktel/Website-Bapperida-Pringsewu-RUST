<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    Users,
    ChevronRight,
    CheckCircle2,
    Briefcase,
    GraduationCap,
    User,
} from 'lucide-vue-next';

interface OfficialProfileItem {
    id: string;
    unit_code: string;
    level_type: 'kaban' | 'sekretaris' | 'sekretariat_unit' | 'bidang' | string;
    position_title: string;
    full_unit_name: string;
    official_name: string;
    nip: string;
    photo_path: string | null;
    rank_grade: string | null;
    role_category: string | null;
    scope_summary: string | null;
    education: string[];
    experience: string[];
    is_functional: boolean;
}

interface Props {
    officials: OfficialProfileItem[];
}

const props = defineProps<Props>();

const kaban = computed(() => props.officials.find((o) => o.level_type === 'kaban') ?? null);
const sekretariatPejabat = computed(() =>
    props.officials.filter((o) => o.level_type === 'sekretaris' || o.level_type === 'sekretariat_unit')
);
const bidangPejabat = computed(() => props.officials.filter((o) => o.level_type === 'bidang'));
const focusedOfficialId = ref<string | null>(null);

onMounted(() => {
    if (typeof window === 'undefined') return;
    const id = new URLSearchParams(window.location.search).get('pejabat')?.trim();
    if (!id) return;
    focusedOfficialId.value = id;
    void nextTick(() => {
        const el = document.getElementById(`pejabat-${id}`);
        if (el) {
            el.scrollIntoView({ behavior: 'smooth', block: 'center' });
        }
    });
});
</script>

<template>
    <Head>
        <title>Profil Pejabat - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Mengenal lebih dekat jajaran pimpinan, sekretariat, dan kepala bidang teknis BAPPERIDA Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Profil Pejabat">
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
                    <span class="font-bold text-[#024425]" aria-current="page">Profil Pejabat</span>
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
                    Jajaran Pimpinan &amp; Pejabat BAPPERIDA
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    Profil Pejabat BAPPERIDA
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    Mengenal lebih dekat jajaran aparatur pimpinan, sekretariat, dan kepala bidang teknis yang berdedikasi mengawal arah kebijakan pembangunan Kabupaten Pringsewu.
                </p>
            </div>
        </section>

        <!-- Main Content -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-14">
                <!-- 1. EXECUTIVE SPOTLIGHT: KEPALA BAPPERIDA -->
                <section
                    v-if="kaban"
                    :id="`pejabat-${kaban.id}`"
                    :class="[
                        focusedOfficialId === kaban.id ? 'ring-2 ring-[#006c3a] border-[#006c3a] shadow-md' : 'border-slate-200/90',
                        'rounded-lg bg-white border shadow-xs overflow-hidden transition-all',
                    ]"
                >
                    <div class="h-2.5 bg-gradient-to-r from-[#024425] via-[#006c3a] to-amber-500" />

                    <div class="p-6 sm:p-9 lg:p-10 space-y-8">
                        <div class="flex flex-col sm:flex-row items-start sm:items-center gap-6 pb-7 border-b border-slate-100">
                            <div class="w-28 h-32 sm:w-36 sm:h-40 rounded-md overflow-hidden shadow-md border-2 border-slate-100 bg-slate-100 shrink-0 flex items-center justify-center">
                                <img
                                    v-if="kaban.photo_path"
                                    :src="kaban.photo_path"
                                    :alt="kaban.official_name"
                                    class="w-full h-full object-cover object-top"
                                />
                                <User v-else class="w-12 h-12 text-slate-400" />
                            </div>

                            <div class="space-y-1.5 grow">
                                <span v-if="kaban.role_category" class="block text-xs font-extrabold uppercase tracking-[0.14em] text-[#006c3a]">
                                    {{ kaban.role_category }}
                                </span>
                                <h2 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight">
                                    {{ kaban.official_name }}
                                </h2>
                                <p class="text-xs sm:text-sm font-bold text-slate-600 uppercase tracking-wider">
                                    {{ kaban.full_unit_name || kaban.position_title }}
                                </p>
                            </div>
                        </div>

                        <!-- Grid 3 Kolom: Biodata, Pendidikan, Pengalaman -->
                        <div class="grid grid-cols-1 md:grid-cols-12 gap-7">
                            <!-- Data Kepegawaian -->
                            <div class="md:col-span-4 space-y-3">
                                <div class="flex items-center gap-2 text-[#024425] font-extrabold text-xs uppercase tracking-wider">
                                    <Users class="w-4 h-4 text-[#006c3a]" />
                                    <span>Data Kepegawaian</span>
                                </div>

                                <div class="p-4 rounded-md bg-slate-50 border border-slate-200/80 space-y-3 text-xs">
                                    <div>
                                        <span class="text-slate-400 block text-[10px] uppercase font-bold">Nama Lengkap</span>
                                        <span class="font-bold text-slate-900">{{ kaban.official_name }}</span>
                                    </div>
                                    <div>
                                        <span class="text-slate-400 block text-[10px] uppercase font-bold">NIP Resmi</span>
                                        <span class="font-mono font-bold text-slate-800">{{ kaban.nip }}</span>
                                    </div>
                                    <div v-if="kaban.rank_grade">
                                        <span class="text-slate-400 block text-[10px] uppercase font-bold">Pangkat / Golongan</span>
                                        <span class="font-bold text-[#006c3a]">{{ kaban.rank_grade }}</span>
                                    </div>
                                    <div>
                                        <span class="text-slate-400 block text-[10px] uppercase font-bold">Jabatan Definitif</span>
                                        <span class="font-bold text-slate-900">{{ kaban.scope_summary || kaban.full_unit_name }}</span>
                                    </div>
                                </div>
                            </div>

                            <!-- Riwayat Pendidikan -->
                            <div class="md:col-span-4 space-y-3">
                                <div class="flex items-center gap-2 text-[#024425] font-extrabold text-xs uppercase tracking-wider">
                                    <GraduationCap class="w-4 h-4 text-[#006c3a]" />
                                    <span>Riwayat Pendidikan</span>
                                </div>

                                <ul class="space-y-2.5 text-xs text-slate-700">
                                    <li
                                        v-for="(edu, idx) in kaban.education"
                                        :key="idx"
                                        class="p-3 rounded-md bg-slate-50 border border-slate-200/80 flex items-start gap-2.5"
                                    >
                                        <CheckCircle2 class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                                        <span class="leading-relaxed font-medium">{{ edu }}</span>
                                    </li>
                                </ul>
                            </div>

                            <!-- Pengalaman Jabatan -->
                            <div class="md:col-span-4 space-y-3">
                                <div class="flex items-center gap-2 text-[#024425] font-extrabold text-xs uppercase tracking-wider">
                                    <Briefcase class="w-4 h-4 text-[#006c3a]" />
                                    <span>Pengalaman Jabatan</span>
                                </div>

                                <ul class="space-y-2.5 text-xs text-slate-700">
                                    <li
                                        v-for="(exp, idx) in kaban.experience"
                                        :key="idx"
                                        class="p-3 rounded-md bg-slate-50 border border-slate-200/80 flex items-start gap-2.5"
                                    >
                                        <span class="w-1.5 h-1.5 rounded-full bg-[#006c3a] mt-1.5 shrink-0" />
                                        <span class="leading-relaxed">{{ exp }}</span>
                                    </li>
                                </ul>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- 2. SECTION: JAJARAN SEKRETARIAT -->
                <section v-if="sekretariatPejabat.length > 0" class="space-y-6">
                    <div class="text-center max-w-2xl mx-auto space-y-1.5">
                        <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em] block">
                            Tata Kelola Administrasi &amp; Perencanaan
                        </span>
                        <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                            Pejabat Sekretariat Badan
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600">
                            Mendukung tata laksana kepegawaian, keuangan, dan koordinasi fungsional kedinasan BAPPERIDA.
                        </p>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-5">
                        <div
                            v-for="s in sekretariatPejabat"
                            :id="`pejabat-${s.id}`"
                            :key="s.id"
                            :class="[
                                focusedOfficialId === s.id ? 'ring-2 ring-[#006c3a] border-[#006c3a] bg-emerald-50/30 shadow-md' : 'border-slate-200/90 bg-white',
                                'rounded-md border shadow-2xs hover:shadow-sm hover:border-[#006c3a] transition-all p-5 flex flex-col justify-between border-t-2 border-t-[#024425]',
                            ]"
                        >
                            <div class="space-y-4 text-center">
                                <div class="w-24 h-28 mx-auto rounded-md overflow-hidden shadow-sm border border-slate-200 bg-slate-100 flex items-center justify-center">
                                    <img
                                        v-if="s.photo_path"
                                        :src="s.photo_path"
                                        :alt="s.official_name"
                                        class="w-full h-full object-cover object-top"
                                    />
                                    <User v-else class="w-9 h-9 text-slate-400" />
                                </div>

                                <div class="space-y-1">
                                    <span class="inline-block text-[10px] font-extrabold px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] uppercase tracking-wider">
                                        {{ s.role_category || (s.is_functional ? 'Jabatan Fungsional' : 'Pejabat Struktural') }}
                                    </span>
                                    <h3 class="text-xs sm:text-sm font-extrabold text-slate-900 leading-snug pt-1">
                                        {{ s.official_name }}
                                    </h3>
                                    <p class="text-[11px] font-semibold text-[#006c3a]">
                                        {{ s.full_unit_name || s.position_title }}
                                    </p>
                                </div>
                            </div>

                            <div class="mt-4 pt-3 border-t border-slate-100 text-center">
                                <span class="text-[10px] text-slate-400 uppercase font-bold block">NIP Resmi</span>
                                <span class="text-xs font-mono font-semibold text-slate-700">{{ s.nip }}</span>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- 3. SECTION: JAJARAN KEPALA BIDANG TEKNIS -->
                <section v-if="bidangPejabat.length > 0" class="space-y-6 pt-8 border-t border-slate-200">
                    <div class="text-center max-w-2xl mx-auto space-y-1.5">
                        <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em] block">
                            Unit Pelaksana Teknis Operasional
                        </span>
                        <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                            Kepala Bidang Teknis BAPPERIDA
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600">
                            Mengawal 5 sektor strategis perencanaan makro, tata ruang, sumber daya manusia, ekonomi agribisnis, dan inovasi daerah.
                        </p>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-5">
                        <div
                            v-for="b in bidangPejabat"
                            :id="`pejabat-${b.id}`"
                            :key="b.id"
                            :class="[
                                focusedOfficialId === b.id ? 'ring-2 ring-[#006c3a] border-[#006c3a] bg-emerald-50/30 shadow-md' : 'border-slate-200/90 bg-white',
                                'rounded-md border shadow-2xs hover:shadow-sm hover:border-[#006c3a] transition-all p-5 flex flex-col justify-between',
                            ]"
                        >
                            <div class="space-y-4">
                                <div class="flex items-center gap-4">
                                    <div class="w-20 h-24 rounded-md overflow-hidden shadow-sm border border-slate-200 bg-slate-100 shrink-0 flex items-center justify-center">
                                        <img
                                            v-if="b.photo_path"
                                            :src="b.photo_path"
                                            :alt="b.official_name"
                                            class="w-full h-full object-cover object-top"
                                        />
                                        <User v-else class="w-8 h-8 text-slate-400" />
                                    </div>

                                    <div class="space-y-1 min-w-0">
                                        <span class="inline-block text-[10px] font-extrabold px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] uppercase tracking-wider">
                                            BIDANG {{ b.unit_code }}
                                        </span>
                                        <h3 class="text-xs sm:text-sm font-extrabold text-slate-900 leading-snug">
                                            {{ b.official_name }}
                                        </h3>
                                        <p class="text-[11px] text-[#006c3a] font-semibold leading-tight">
                                            Kepala {{ b.full_unit_name || b.position_title }}
                                        </p>
                                    </div>
                                </div>

                                <div v-if="b.scope_summary" class="pt-2.5 border-t border-slate-100 space-y-1">
                                    <div class="text-[10px] text-slate-400 uppercase font-bold">Fokus Substansi</div>
                                    <p class="text-xs text-slate-600 leading-relaxed">{{ b.scope_summary }}</p>
                                </div>
                            </div>

                            <div class="mt-4 pt-3 border-t border-slate-100 flex items-center justify-between text-[11px]">
                                <span class="font-mono font-semibold text-slate-600">NIP. {{ b.nip }}</span>
                                <span class="flex items-center gap-1 text-[#006c3a] font-bold">
                                    <CheckCircle2 class="w-3.5 h-3.5" /> Aktif
                                </span>
                            </div>
                        </div>
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>

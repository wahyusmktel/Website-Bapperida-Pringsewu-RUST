<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    X,
    UserCheck,
    Building2,
    Scale,
} from 'lucide-vue-next';

interface OrgNodeItem {
    id: string;
    unit_code: string;
    level_type: 'kaban' | 'sekretaris' | 'sekretariat_unit' | 'bidang' | string;
    position_title: string;
    full_unit_name: string;
    official_name: string;
    nip: string;
    is_functional: boolean;
    has_functional_group: boolean;
    photo_path: string | null;
    sort_order: number;
}

interface Props {
    nodes: OrgNodeItem[];
}

const props = defineProps<Props>();

const kaban = computed(() => props.nodes.find((n) => n.level_type === 'kaban') ?? null);
const sekretaris = computed(() => props.nodes.find((n) => n.level_type === 'sekretaris') ?? null);
const sekretariatStructural = computed(() =>
    props.nodes.filter((n) => n.level_type === 'sekretariat_unit' && !n.is_functional)
);
const sekretariatFunctional = computed(() =>
    props.nodes.filter((n) => n.level_type === 'sekretariat_unit' && n.is_functional)
);
const bidangList = computed(() => props.nodes.filter((n) => n.level_type === 'bidang'));

const selectedNode = ref<OrgNodeItem | null>(null);
</script>

<template>
    <Head>
        <title>Struktur Organisasi - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Bagan Susunan Organisasi dan Tata Kerja (SOTK) BAPPERIDA Kabupaten Pringsewu berdasarkan Perbup No. 38 Tahun 2025."
        />
    </Head>

    <PublicLayout title="Struktur Organisasi">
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
                    <span class="font-bold text-[#024425]" aria-current="page">Struktur Organisasi</span>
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
                    Tata Hubungan Kelembagaan SOTK Resmi
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    Struktur Organisasi BAPPERIDA
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu berdasarkan Perbup No. 38 Tahun 2025. Klik pada kotak jabatan untuk melihat detail unit kerja.
                </p>
            </div>
        </section>

        <!-- Main Content -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-10">
                <!-- Institutional Header -->
                <div class="text-center max-w-3xl mx-auto space-y-1.5">
                    <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em] block">
                        Bagan Susunan Organisasi &amp; Tata Kerja (SOTK)
                    </span>
                    <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                        BADAN PERENCANAAN PEMBANGUNAN, RISET DAN INOVASI DAERAH
                    </h2>
                    <p class="text-xs sm:text-sm font-bold text-slate-600 uppercase tracking-wider">
                        KABUPATEN PRINGSEWU
                    </p>
                </div>

                <!-- Interactive Visual Tree Container (Garis Solid Komando & Putus-putus Fungsional 100% Terhubung Presisi) -->
                <div class="bg-white rounded-lg border border-slate-200/90 shadow-xs p-5 sm:p-8 overflow-x-auto">
                    <div class="w-[1040px] mx-auto relative select-none">
                        <!-- ======================================================
                             BAGIAN ATAS: KABAN + BATANG KOMANDO + SEKRETARIS + SUB-UNIT
                             ====================================================== -->
                        <div class="relative h-[388px]">
                            <!-- SVG KONEKTOR PRESISI (LEVEL 1 & LEVEL 2) -->
                            <svg
                                viewBox="0 0 1040 388"
                                class="absolute inset-0 w-full h-full pointer-events-none"
                                fill="none"
                                xmlns="http://www.w3.org/2000/svg"
                                aria-hidden="true"
                            >
                                <!-- 1. Batang Vertikal Komando Utama (Solid): dari bawah KABAN (y=102) lurus ke busbar 5 bidang (y=388) -->
                                <line x1="520" y1="102" x2="520" y2="388" stroke="#0F172A" stroke-width="2.5" />

                                <!-- 2. Cabang Horizontal Komando (Solid): dari batang utama (x=520) ke kiri SEKRETARIS (x=576) -->
                                <line
                                    v-if="sekretaris"
                                    x1="520"
                                    y1="176"
                                    x2="576"
                                    y2="176"
                                    stroke="#0F172A"
                                    stroke-width="2.5"
                                />

                                <!-- 3. Garis Vertikal Komando (Solid): dari bawah SEKRETARIS (y=226) ke atas KASUBBAG UMPEG (y=266) -->
                                <line
                                    v-if="sekretaris && sekretariatStructural.length > 0"
                                    x1="640"
                                    y1="226"
                                    x2="640"
                                    y2="266"
                                    stroke="#0F172A"
                                    stroke-width="2.5"
                                />

                                <!-- 4. Konektor Koordinasi / Fungsional (Putus-putus): dari kanan SEKRETARIS (x=796, y=176) ke 2 JF -->
                                <template v-if="sekretaris && sekretariatFunctional.length >= 2">
                                    <!-- Horizontal putus-putus keluar dari kanan SEKRETARIS ke titik tengah 2 JF (x=888) -->
                                    <line
                                        x1="796"
                                        y1="176"
                                        x2="888"
                                        y2="176"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                        stroke-dasharray="5 5"
                                    />
                                    <!-- Vertikal putus-putus turun ke garis cabang JF (y=240) -->
                                    <line
                                        x1="888"
                                        y1="176"
                                        x2="888"
                                        y2="240"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                        stroke-dasharray="5 5"
                                    />
                                    <!-- Garis horizontal cabang membentang tepat antara tengah JF 1 (x=809) dan JF 2 (x=967) -->
                                    <line
                                        x1="809"
                                        y1="240"
                                        x2="967"
                                        y2="240"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                    />
                                    <!-- Turun putus-putus ke JF 1 (x=809, y=240..266) -->
                                    <line
                                        x1="809"
                                        y1="240"
                                        x2="809"
                                        y2="266"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                        stroke-dasharray="4 4"
                                    />
                                    <!-- Turun putus-putus ke JF 2 (x=967, y=240..266) -->
                                    <line
                                        x1="967"
                                        y1="240"
                                        x2="967"
                                        y2="266"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                        stroke-dasharray="4 4"
                                    />
                                </template>
                                <!-- Fallback jika hanya 1 JF Sekretariat -->
                                <template v-else-if="sekretaris && sekretariatFunctional.length === 1">
                                    <line
                                        x1="796"
                                        y1="176"
                                        x2="809"
                                        y2="176"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                        stroke-dasharray="5 5"
                                    />
                                    <line
                                        x1="809"
                                        y1="176"
                                        x2="809"
                                        y2="266"
                                        stroke="#0F172A"
                                        stroke-width="2.5"
                                        stroke-dasharray="5 5"
                                    />
                                </template>
                            </svg>

                            <!-- LEVEL 1: KABAN BAPPERIDA (x=375..665, y=0..102, center x=520) -->
                            <button
                                v-if="kaban"
                                type="button"
                                class="absolute top-0 left-[375px] w-[290px] h-[102px] rounded-md overflow-hidden border-2 border-emerald-500 shadow-md bg-white hover:shadow-lg transition-all flex flex-col cursor-pointer"
                                @click="selectedNode = kaban"
                            >
                                <div class="bg-emerald-600 text-white text-center py-2 px-3 font-extrabold text-xs uppercase tracking-wider shrink-0">
                                    {{ kaban.position_title }}
                                </div>
                                <div class="px-3 py-2 text-center flex flex-col items-center justify-center grow space-y-1">
                                    <div class="text-xs sm:text-[13px] font-extrabold text-slate-900 leading-tight">
                                        {{ kaban.official_name }}
                                    </div>
                                    <div class="text-[11px] font-mono font-semibold text-emerald-700 bg-emerald-50 py-0.5 px-2 rounded-xs">
                                        NIP. {{ kaban.nip }}
                                    </div>
                                </div>
                            </button>

                            <!-- LEVEL 2: SEKRETARIS (x=576..796, y=126..226, center y=176) -->
                            <button
                                v-if="sekretaris"
                                type="button"
                                class="absolute top-[126px] left-[576px] w-[220px] h-[100px] rounded-md overflow-hidden border-2 border-emerald-500 shadow-sm bg-white hover:shadow-md transition-all flex flex-col cursor-pointer"
                                @click="selectedNode = sekretaris"
                            >
                                <div class="bg-emerald-600 text-white text-center py-1.5 px-3 font-extrabold text-xs uppercase tracking-wider shrink-0">
                                    {{ sekretaris.position_title }}
                                </div>
                                <div class="px-2.5 py-2 text-center flex flex-col items-center justify-center grow space-y-1">
                                    <div class="text-[11px] font-extrabold text-slate-900 leading-tight">
                                        {{ sekretaris.official_name }}
                                    </div>
                                    <div class="text-[10px] font-mono font-semibold text-emerald-700 bg-emerald-50 py-0.5 px-1.5 rounded-xs">
                                        NIP. {{ sekretaris.nip }}
                                    </div>
                                </div>
                            </button>

                            <!-- LEVEL 2B-1: KASUBBAG UMPEG (Struktural, tepat di bawah SEKRETARIS: x=556..724, center x=640, y=266) -->
                            <button
                                v-if="sekretariatStructural[0]"
                                type="button"
                                class="absolute top-[266px] left-[556px] w-[168px] h-[100px] rounded-md overflow-hidden border-2 border-emerald-500 shadow-2xs bg-white hover:shadow-md transition-all flex flex-col cursor-pointer"
                                @click="selectedNode = sekretariatStructural[0]"
                            >
                                <div class="bg-emerald-600 text-white text-center py-1.5 px-2 font-extrabold text-[10px] uppercase tracking-wider shrink-0 leading-tight">
                                    {{ sekretariatStructural[0].position_title }}
                                </div>
                                <div class="px-2 py-2 text-center flex flex-col items-center justify-center grow space-y-1">
                                    <div class="text-[11px] font-extrabold text-slate-900 leading-tight">
                                        {{ sekretariatStructural[0].official_name }}
                                    </div>
                                    <div class="text-[9.5px] font-mono font-semibold text-emerald-700">
                                        NIP. {{ sekretariatStructural[0].nip }}
                                    </div>
                                </div>
                            </button>

                            <!-- LEVEL 2B-2: JF PERENCANA AHLI MUDA (Fungsional: x=736..882, center x=809, y=266) -->
                            <button
                                v-if="sekretariatFunctional[0]"
                                type="button"
                                class="absolute top-[266px] left-[736px] w-[146px] h-[100px] rounded-md overflow-hidden border-2 border-dashed border-emerald-500 shadow-2xs bg-emerald-50/35 hover:shadow-md transition-all flex flex-col cursor-pointer"
                                @click="selectedNode = sekretariatFunctional[0]"
                            >
                                <div class="bg-emerald-600 text-white text-center py-1.5 px-1.5 font-extrabold text-[9.5px] uppercase tracking-wider shrink-0 leading-tight">
                                    {{ sekretariatFunctional[0].position_title }}
                                </div>
                                <div class="px-2 py-1.5 text-center flex flex-col items-center justify-center grow space-y-1">
                                    <div class="text-[10.5px] font-extrabold text-slate-900 leading-tight">
                                        {{ sekretariatFunctional[0].official_name }}
                                    </div>
                                    <div class="text-[9px] font-mono font-semibold text-emerald-700">
                                        NIP. {{ sekretariatFunctional[0].nip }}
                                    </div>
                                </div>
                            </button>

                            <!-- LEVEL 2B-3: JF ANALIS KEUANGAN PUSAT DAN DAERAH AHLI MUDA (Fungsional: x=894..1040, center x=967, y=266) -->
                            <button
                                v-if="sekretariatFunctional[1]"
                                type="button"
                                class="absolute top-[266px] left-[894px] w-[146px] h-[100px] rounded-md overflow-hidden border-2 border-dashed border-emerald-500 shadow-2xs bg-emerald-50/35 hover:shadow-md transition-all flex flex-col cursor-pointer"
                                @click="selectedNode = sekretariatFunctional[1]"
                            >
                                <div class="bg-emerald-600 text-white text-center py-1 px-1.5 font-extrabold text-[8.5px] uppercase tracking-wider shrink-0 leading-tight">
                                    {{ sekretariatFunctional[1].position_title }}
                                </div>
                                <div class="px-2 py-1.5 text-center flex flex-col items-center justify-center grow space-y-1">
                                    <div class="text-[10.5px] font-extrabold text-slate-900 leading-tight">
                                        {{ sekretariatFunctional[1].official_name }}
                                    </div>
                                    <div class="text-[9px] font-mono font-semibold text-emerald-700">
                                        NIP. {{ sekretariatFunctional[1].nip }}
                                    </div>
                                </div>
                            </button>
                        </div>

                        <!-- ======================================================
                             LEVEL 3: BUSBAR KOMANDO + 5 BIDANG TEKNIS + JF BIDANG
                             ====================================================== -->
                        <div v-if="bidangList.length > 0" class="relative">
                            <!-- Garis Horizontal Busbar (membentang TEPAT dari titik tengah kolom 1 ke titik tengah kolom terakhir) -->
                            <div
                                class="relative h-8 w-full"
                                aria-hidden="true"
                            >
                                <div
                                    class="absolute top-0 h-[2.5px] bg-slate-900"
                                    :style="{
                                        left: `calc((100% - ${(bidangList.length - 1) * 16}px) / ${bidangList.length * 2})`,
                                        right: `calc((100% - ${(bidangList.length - 1) * 16}px) / ${bidangList.length * 2})`,
                                    }"
                                />
                                <!-- Garis Vertikal Turun dari Busbar ke masing-masing Kepala Bidang -->
                                <div
                                    class="grid h-full"
                                    :style="{ gridTemplateColumns: `repeat(${bidangList.length}, minmax(0, 1fr))`, columnGap: '16px' }"
                                >
                                    <div
                                        v-for="b in bidangList"
                                        :key="`line-${b.id}`"
                                        class="flex justify-center"
                                    >
                                        <div class="w-[2.5px] h-full bg-slate-900" />
                                    </div>
                                </div>
                            </div>

                            <!-- 5 Kolom Kartu Kepala Bidang + Garis Putus-putus + Kotak Jabatan Fungsional -->
                            <div
                                class="grid"
                                :style="{ gridTemplateColumns: `repeat(${bidangList.length}, minmax(0, 1fr))`, columnGap: '16px' }"
                            >
                                <div
                                    v-for="b in bidangList"
                                    :key="b.id"
                                    class="flex flex-col items-center"
                                >
                                    <!-- Card Kepala Bidang -->
                                    <button
                                        type="button"
                                        class="w-full rounded-md overflow-hidden border-2 border-emerald-500 shadow-sm bg-white hover:shadow-md transition-all flex flex-col justify-between min-h-[128px] cursor-pointer"
                                        @click="selectedNode = b"
                                    >
                                        <div class="bg-emerald-600 text-white text-center py-1.5 px-2 font-extrabold text-[11px] uppercase tracking-wider shrink-0">
                                            {{ b.position_title }}
                                        </div>
                                        <div class="p-3 text-center space-y-1 flex flex-col justify-center grow">
                                            <div class="text-xs font-extrabold text-slate-900 leading-tight">
                                                {{ b.official_name }}
                                            </div>
                                            <div class="text-[10px] font-mono font-semibold text-emerald-700 bg-emerald-50/80 py-0.5 px-1.5 rounded-xs inline-block mx-auto">
                                                NIP. {{ b.nip }}
                                            </div>
                                        </div>
                                    </button>

                                    <!-- Garis Putus-putus Fungsional (tersambung persis tanpa gap ke atas & bawah) -->
                                    <template v-if="b.has_functional_group">
                                        <div class="w-0 h-9 border-l-[2.5px] border-dashed border-slate-900" />
                                        <div class="w-full rounded-md overflow-hidden border-2 border-dashed border-emerald-500 bg-emerald-50/40 p-2.5 text-center shadow-2xs">
                                            <div class="bg-emerald-600 text-white rounded-xs py-1 px-2 text-[10px] font-bold uppercase tracking-wider">
                                                JABATAN FUNGSIONAL
                                            </div>
                                            <p class="text-[10px] text-slate-600 mt-1 leading-tight">
                                                Pejabat Fungsional / Tim Kerja Terkait
                                            </p>
                                        </div>
                                    </template>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Dasar Hukum Resmi -->
                <div class="p-5 sm:p-6 rounded-md bg-white border border-slate-200/90 shadow-xs flex items-start gap-4">
                    <div class="w-10 h-10 rounded-full bg-emerald-50 text-emerald-700 flex items-center justify-center shrink-0">
                        <Scale class="w-5 h-5" />
                    </div>
                    <div class="space-y-1">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-slate-900">
                            Landasan Hukum Resmi
                        </h3>
                        <p class="text-xs sm:text-sm text-slate-700 leading-relaxed">
                            <strong>Dasar:</strong> Perbup No. 38 Tahun 2025 Kabupaten Pringsewu mengatur tentang Perubahan atas Peraturan Bupati Nomor 40 Tahun 2021 mengenai Struktur Organisasi dan Tata Kerja (SOTK) serta Penyesuaian Jabatan PNS di lingkungan Pemerintah Kabupaten Pringsewu.
                        </p>
                    </div>
                </div>

                <!-- Keterangan Garis Bagan -->
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <div class="p-4 rounded-md bg-white border border-slate-200 flex items-center gap-3">
                        <div class="w-8 h-1 bg-slate-800 rounded-xs shrink-0" />
                        <span class="text-xs text-slate-700">
                            <strong>Garis Solid (Komando):</strong> Hubungan hierarki kewenangan komando kedinasan langsung antar-jenjang jabatan.
                        </span>
                    </div>
                    <div class="p-4 rounded-md bg-white border border-slate-200 flex items-center gap-3">
                        <div class="w-8 h-1 border-t-2 border-dashed border-slate-700 shrink-0" />
                        <span class="text-xs text-slate-700">
                            <strong>Garis Putus-putus (Fungsional/Koordinasi):</strong> Hubungan penugasan fungsional keahlian dan koordinasi teknis.
                        </span>
                    </div>
                </div>
            </div>
        </main>

        <!-- MODAL DETAIL PEJABAT / UNIT KERJA -->
        <Teleport to="body">
            <div
                v-if="selectedNode"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-4"
                @click.self="selectedNode = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-md overflow-hidden">
                    <div class="relative px-5 py-4 bg-[#024425] text-white overflow-hidden">
                        <img src="/images/backgrounds/modal_header_tapis_gajah.jpg" alt="" class="absolute inset-0 w-full h-full object-cover opacity-25 pointer-events-none" aria-hidden="true" />
                        <div class="relative z-10 flex items-start justify-between gap-3">
                            <div>
                                <span class="text-[10px] font-extrabold uppercase tracking-wider text-emerald-300">
                                    {{ selectedNode.is_functional ? 'Jabatan Fungsional' : 'Jabatan Struktural' }} • {{ selectedNode.unit_code }}
                                </span>
                                <h3 class="text-base font-extrabold leading-snug mt-0.5">{{ selectedNode.position_title }}</h3>
                            </div>
                            <button type="button" class="p-1 rounded-xs bg-black/30 hover:bg-black/50 text-white cursor-pointer" @click="selectedNode = null">
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-5 space-y-4">
                        <div class="flex items-start gap-3">
                            <div class="w-10 h-10 rounded-sm bg-emerald-50 border border-emerald-200 text-[#024425] flex items-center justify-center shrink-0">
                                <UserCheck class="w-5 h-5 text-[#006c3a]" />
                            </div>
                            <div>
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Pejabat Pengampu</span>
                                <p class="text-sm font-extrabold text-slate-900">{{ selectedNode.official_name }}</p>
                                <p class="text-xs font-mono font-semibold text-[#006c3a] mt-0.5">NIP. {{ selectedNode.nip }}</p>
                            </div>
                        </div>

                        <div v-if="selectedNode.full_unit_name" class="rounded-sm bg-slate-50 border border-slate-200/80 p-3.5 flex items-start gap-2.5 text-xs">
                            <Building2 class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                            <div>
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Unit Kerja / Bidang</span>
                                <span class="font-semibold text-slate-800">{{ selectedNode.full_unit_name }}</span>
                            </div>
                        </div>
                    </div>

                    <div class="px-5 py-3 bg-slate-50 border-t border-slate-200 flex justify-end">
                        <button type="button" class="px-4 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer" @click="selectedNode = null">
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

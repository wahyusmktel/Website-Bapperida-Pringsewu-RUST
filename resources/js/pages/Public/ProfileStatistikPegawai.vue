<script setup lang="ts">
import { ref, computed } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    BarChart3,
    ChevronRight,
    Users,
    Award,
    CheckCircle2,
    Search,
    Shield,
    Briefcase,
} from 'lucide-vue-next';

interface EmployeeItem {
    id: string;
    sort_order: number;
    name: string;
    rank_grade: string;
    position: string;
    category: 'Struktural' | 'Fungsional' | 'Pelaksana/PPPK' | string;
}

interface Props {
    employees: EmployeeItem[];
}

const props = defineProps<Props>();

const searchQuery = ref('');
const selectedCategory = ref('Semua');

const totalCount = computed(() => props.employees.length);

// Hitung statistik golongan & rumpun secara real-time dari MariaDB
const golIVCount = computed(() =>
    props.employees.filter((e) => e.rank_grade.includes('IV.')).length
);
const golIIICount = computed(() =>
    props.employees.filter((e) => e.rank_grade.includes('III.')).length
);
const golIIICheckPppk = (rank: string) =>
    rank.includes('PPPK') ||
    rank.trim() === 'IX' ||
    rank.trim() === 'V' ||
    rank.trim() === 'I';
const pppkCount = computed(() =>
    props.employees.filter((e) => golIIICheckPppk(e.rank_grade)).length
);
const golIICount = computed(() =>
    props.employees.filter(
        (e) =>
            !e.rank_grade.includes('IV.') &&
            !e.rank_grade.includes('III.') &&
            !golIIICheckPppk(e.rank_grade)
    ).length
);

const strukturalCount = computed(() =>
    props.employees.filter((e) => e.category === 'Struktural').length
);
const fungsionalCount = computed(() =>
    props.employees.filter((e) => e.category === 'Fungsional').length
);
const pelaksanaCount = computed(() =>
    props.employees.filter((e) => e.category === 'Pelaksana/PPPK').length
);

const pct = (n: number) =>
    totalCount.value > 0 ? ((n / totalCount.value) * 100).toFixed(1) : '0.0';

const filteredEmployees = computed(() => {
    const q = searchQuery.value.toLowerCase().trim();
    return props.employees.filter((emp) => {
        const matchesCategory =
            selectedCategory.value === 'Semua' || emp.category === selectedCategory.value;
        const matchesSearch =
            !q ||
            emp.name.toLowerCase().includes(q) ||
            emp.rank_grade.toLowerCase().includes(q) ||
            emp.position.toLowerCase().includes(q);
        return matchesCategory && matchesSearch;
    });
});

const getRankBadgeClass = (rank: string) => {
    if (rank.includes('IV.')) return 'bg-emerald-50 text-[#024425] border-emerald-200';
    if (rank.includes('III.')) return 'bg-teal-50 text-teal-800 border-teal-200';
    if (rank.includes('II.')) return 'bg-sky-50 text-sky-800 border-sky-200';
    if (golIIICheckPppk(rank)) return 'bg-amber-50 text-amber-800 border-amber-200';
    return 'bg-slate-100 text-slate-800 border-slate-200';
};
</script>

<template>
    <Head>
        <title>Statistik Pegawai - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Data resmi kepegawaian dan statistik nominatif aparatur BAPPERIDA Kabupaten Pringsewu meliputi komposisi pangkat, golongan, dan rumpun jabatan."
        />
    </Head>

    <PublicLayout title="Statistik Pegawai">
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
                    <span class="font-bold text-[#024425]" aria-current="page">Statistik Pegawai</span>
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
                    Demografi Aparatur Pemerintah
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    Statistik Pegawai BAPPERIDA
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    Data resmi kepegawaian Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu meliputi komposisi pangkat, golongan, dan formasi jabatan.
                </p>
            </div>
        </section>

        <!-- Main Content (Soft UI dengan Border Radius Lembut sesuai permintaan) -->
        <main class="py-12 sm:py-16 bg-slate-50/60">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-14">
                <!-- 1. STATISTIC HIGHLIGHT CARDS -->
                <section class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
                    <div class="p-6 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-2">
                        <div class="flex items-center justify-between text-slate-500 text-xs font-semibold">
                            <span>Total Aparatur</span>
                            <Users class="w-4 h-4 text-[#006c3a]" />
                        </div>
                        <div class="flex items-baseline gap-2">
                            <span class="text-3xl sm:text-4xl font-extrabold text-slate-900 tabular-nums">{{ totalCount }}</span>
                            <span class="text-xs font-bold text-[#006c3a]">Orang</span>
                        </div>
                        <p class="text-[11px] text-slate-500">PNS dan PPPK Resmi Aktif</p>
                    </div>

                    <div class="p-6 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-2">
                        <div class="flex items-center justify-between text-slate-500 text-xs font-semibold">
                            <span>Golongan IV (Pembina)</span>
                            <Shield class="w-4 h-4 text-[#024425]" />
                        </div>
                        <div class="flex items-baseline gap-2">
                            <span class="text-3xl sm:text-4xl font-extrabold text-[#024425] tabular-nums">{{ golIVCount }}</span>
                            <span class="text-xs font-bold text-slate-600">Pejabat</span>
                        </div>
                        <p class="text-[11px] text-slate-500">{{ pct(golIVCount) }}% dari total aparatur</p>
                    </div>

                    <div class="p-6 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-2">
                        <div class="flex items-center justify-between text-slate-500 text-xs font-semibold">
                            <span>Golongan III (Penata)</span>
                            <Briefcase class="w-4 h-4 text-teal-700" />
                        </div>
                        <div class="flex items-baseline gap-2">
                            <span class="text-3xl sm:text-4xl font-extrabold text-teal-700 tabular-nums">{{ golIIICount }}</span>
                            <span class="text-xs font-bold text-slate-600">Aparatur</span>
                        </div>
                        <p class="text-[11px] text-slate-500">{{ pct(golIIICount) }}% Komposisi Kekuatan Inti ASN</p>
                    </div>

                    <div class="p-6 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-2">
                        <div class="flex items-center justify-between text-slate-500 text-xs font-semibold">
                            <span>PPPK (Ahli &amp; Terampil)</span>
                            <Award class="w-4 h-4 text-amber-600" />
                        </div>
                        <div class="flex items-baseline gap-2">
                            <span class="text-3xl sm:text-4xl font-extrabold text-amber-700 tabular-nums">{{ pppkCount }}</span>
                            <span class="text-xs font-bold text-slate-600">Pegawai</span>
                        </div>
                        <p class="text-[11px] text-slate-500">Golongan IX, V, I &amp; Paruh Waktu</p>
                    </div>
                </section>

                <!-- 2. KOMPOSISI VISUAL: DISTRIBUSI GOLONGAN & JABATAN -->
                <section class="grid grid-cols-1 md:grid-cols-2 gap-8">
                    <!-- Berdasarkan Golongan / Kepangkatan -->
                    <div class="p-6 sm:p-8 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-5">
                        <div class="flex items-center gap-3">
                            <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                                <BarChart3 class="w-5 h-5" />
                            </div>
                            <div>
                                <h2 class="text-sm font-bold text-slate-900">Distribusi Golongan Kepangkatan</h2>
                                <p class="text-[11px] text-slate-500">Berdasarkan data resmi {{ totalCount }} aparatur</p>
                            </div>
                        </div>

                        <div class="space-y-4 pt-2">
                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">Golongan IV (Pembina Tk. I &amp; Pembina)</span>
                                    <span class="font-bold text-[#024425] tabular-nums">{{ golIVCount }} Orang ({{ pct(golIVCount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-emerald-700 rounded-full" :style="{ width: `${pct(golIVCount)}%` }" />
                                </div>
                            </div>

                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">Golongan III (Penata Tk.I, Penata, Penata Muda)</span>
                                    <span class="font-bold text-teal-800 tabular-nums">{{ golIIICount }} Orang ({{ pct(golIIICount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-teal-600 rounded-full" :style="{ width: `${pct(golIIICount)}%` }" />
                                </div>
                            </div>

                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">Golongan II (Pengatur)</span>
                                    <span class="font-bold text-sky-800 tabular-nums">{{ golIICount }} Orang ({{ pct(golIICount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-sky-600 rounded-full" :style="{ width: `${pct(golIICount)}%` }" />
                                </div>
                            </div>

                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">PPPK (Golongan IX, V, I &amp; Paruh Waktu)</span>
                                    <span class="font-bold text-amber-800 tabular-nums">{{ pppkCount }} Orang ({{ pct(pppkCount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-amber-500 rounded-full" :style="{ width: `${pct(pppkCount)}%` }" />
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Berdasarkan Rumpun Formasi Jabatan -->
                    <div class="p-6 sm:p-8 rounded-3xl bg-white border border-slate-200/90 shadow-xs space-y-5">
                        <div class="flex items-center gap-3">
                            <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                                <Users class="w-5 h-5" />
                            </div>
                            <div>
                                <h2 class="text-sm font-bold text-slate-900">Distribusi Rumpun Jabatan</h2>
                                <p class="text-[11px] text-slate-500">Struktural, Fungsional Keahlian &amp; Pelaksana</p>
                            </div>
                        </div>

                        <div class="space-y-4 pt-2">
                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">Pejabat Fungsional Keahlian (Perencana, Analis)</span>
                                    <span class="font-bold text-teal-800 tabular-nums">{{ fungsionalCount }} Orang ({{ pct(fungsionalCount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-teal-600 rounded-full" :style="{ width: `${pct(fungsionalCount)}%` }" />
                                </div>
                            </div>

                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">Pelaksana, Layanan Operasional &amp; Pengadministrasi</span>
                                    <span class="font-bold text-sky-800 tabular-nums">{{ pelaksanaCount }} Orang ({{ pct(pelaksanaCount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-sky-600 rounded-full" :style="{ width: `${pct(pelaksanaCount)}%` }" />
                                </div>
                            </div>

                            <div>
                                <div class="flex justify-between text-xs font-medium mb-1">
                                    <span class="text-slate-700">Pejabat Struktural (Kaban, Sekretaris, 5 Kabid, Kasubag)</span>
                                    <span class="font-bold text-[#024425] tabular-nums">{{ strukturalCount }} Orang ({{ pct(strukturalCount) }}%)</span>
                                </div>
                                <div class="w-full h-2.5 rounded-full bg-slate-100 overflow-hidden">
                                    <div class="h-full bg-emerald-700 rounded-full" :style="{ width: `${pct(strukturalCount)}%` }" />
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- 3. TABEL RESMI PEGAWAI DENGAN PENCARIAN & FILTER -->
                <section class="bg-white rounded-3xl border border-slate-200/90 shadow-xl overflow-hidden p-6 sm:p-8 space-y-6">
                    <div class="flex flex-col md:flex-row md:items-center justify-between gap-4 pb-6 border-b border-slate-100">
                        <div>
                            <h2 class="text-xl sm:text-2xl font-extrabold text-slate-900 tracking-tight">
                                Data {{ totalCount }} Pegawai BAPPERIDA Kabupaten Pringsewu
                            </h2>
                        </div>

                        <div class="flex flex-col sm:flex-row items-center gap-3">
                            <div class="relative w-full sm:w-64">
                                <Search class="w-4 h-4 absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" />
                                <input
                                    v-model="searchQuery"
                                    type="text"
                                    placeholder="Cari nama, pangkat, atau jabatan..."
                                    class="w-full pl-9 pr-3 py-2 text-xs rounded-xl border border-slate-200 focus:outline-none focus:border-[#006c3a] focus:ring-1 focus:ring-[#006c3a] bg-slate-50 focus:bg-white"
                                />
                            </div>

                            <div class="flex items-center gap-1 bg-slate-100 p-1 rounded-xl w-full sm:w-auto overflow-x-auto">
                                <button
                                    v-for="cat in ['Semua', 'Struktural', 'Fungsional', 'Pelaksana/PPPK']"
                                    :key="cat"
                                    type="button"
                                    class="px-3 py-1.5 rounded-lg text-xs font-semibold transition-all whitespace-nowrap cursor-pointer"
                                    :class="selectedCategory === cat ? 'bg-white text-[#024425] shadow-2xs' : 'text-slate-600 hover:text-slate-900'"
                                    @click="selectedCategory = cat"
                                >
                                    {{ cat }}
                                </button>
                            </div>
                        </div>
                    </div>

                    <div class="overflow-x-auto rounded-2xl border border-slate-200">
                        <table class="w-full text-left border-collapse text-xs">
                            <thead>
                                <tr class="bg-gradient-to-r from-[#024425] to-[#006c3a] text-white font-bold uppercase tracking-wider text-[11px]">
                                    <th class="py-3 px-4 text-center w-12">No</th>
                                    <th class="py-3 px-4">Nama Pegawai</th>
                                    <th class="py-3 px-4">Pangkat / Golongan</th>
                                    <th class="py-3 px-4">Jabatan</th>
                                    <th class="py-3 px-4 text-center">Rumpun</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100 bg-white">
                                <tr
                                    v-for="(emp, idx) in filteredEmployees"
                                    :key="emp.id"
                                    class="hover:bg-slate-50/80 transition-colors"
                                >
                                    <td class="py-3 px-4 text-center font-bold text-slate-500 font-mono">
                                        {{ emp.sort_order || idx + 1 }}
                                    </td>
                                    <td class="py-3 px-4 font-bold text-slate-900">
                                        {{ emp.name }}
                                    </td>
                                    <td class="py-3 px-4">
                                        <span
                                            class="inline-block px-2.5 py-1 rounded-md font-mono text-[11px] font-semibold border"
                                            :class="getRankBadgeClass(emp.rank_grade)"
                                        >
                                            {{ emp.rank_grade }}
                                        </span>
                                    </td>
                                    <td class="py-3 px-4 text-slate-700 font-medium">
                                        {{ emp.position }}
                                    </td>
                                    <td class="py-3 px-4 text-center">
                                        <span
                                            class="inline-block px-2.5 py-0.5 rounded-full text-[10px] font-semibold uppercase tracking-wider"
                                            :class="
                                                emp.category === 'Struktural'
                                                    ? 'bg-emerald-50 text-[#024425]'
                                                    : emp.category === 'Fungsional'
                                                      ? 'bg-teal-50 text-teal-800'
                                                      : 'bg-slate-100 text-slate-700'
                                            "
                                        >
                                            {{ emp.category }}
                                        </span>
                                    </td>
                                </tr>
                                <tr v-if="filteredEmployees.length === 0">
                                    <td colspan="5" class="py-8 text-center text-slate-400">
                                        Tidak ditemukan pegawai dengan kata kunci "{{ searchQuery }}".
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>

                    <div class="flex flex-col sm:flex-row items-center justify-between text-xs text-slate-500 pt-2 gap-2">
                        <span>Menampilkan <strong>{{ filteredEmployees.length }}</strong> dari <strong>{{ totalCount }}</strong> pegawai terdaftar.</span>
                        <span class="flex items-center gap-1.5 text-[#006c3a] font-semibold">
                            <CheckCircle2 class="w-4 h-4" /> Data Resmi BAPPERIDA Kab. Pringsewu
                        </span>
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>

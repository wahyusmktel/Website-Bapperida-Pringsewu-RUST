<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    Save,
    Loader2,
    ExternalLink,
    BarChart3,
    TrendingDown,
    Activity,
    MapPin,
} from 'lucide-vue-next';

interface HomeStatsConfig {
    section_enabled: boolean;
    eyebrow: string;
    title: string;
    subtitle: string;
    show_capaian_trend: boolean;
    show_poverty_trend: boolean;
    show_stunting_trend: boolean;
    show_poverty_map: boolean;
}

interface Props {
    config: HomeStatsConfig;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Statistik & Grafik Beranda' },
];

const form = useForm<HomeStatsConfig>({
    section_enabled: props.config.section_enabled ?? true,
    eyebrow: props.config.eyebrow,
    title: props.config.title,
    subtitle: props.config.subtitle,
    show_capaian_trend: props.config.show_capaian_trend ?? true,
    show_poverty_trend: props.config.show_poverty_trend ?? true,
    show_stunting_trend: props.config.show_stunting_trend ?? true,
    show_poverty_map: props.config.show_poverty_map ?? true,
});

const submit = () => {
    if (form.processing) return;
    form.post('/admin/beranda/statistik', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Tersimpan', 'Tampilan Grafik Statistik Beranda berhasil diperbarui.');
        },
        onError: () => {
            notify.error('Gagal Menyimpan', 'Periksa kembali isian formulir Anda.');
        },
    });
};
</script>

<template>
    <Head title="Statistik & Grafik Beranda - Admin BAPPERIDA" />

    <AdminLayout title="Statistik & Grafik Beranda" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h1 class="text-xl font-extrabold text-slate-900">
                        Pengaturan Grafik &amp; Peta Statistik Beranda
                    </h1>
                    <p class="text-xs text-slate-500 mt-1">
                        Pilih grafik atau peta statistik mana saja yang ingin ditampilkan pada halaman Beranda. Seluruh angka otomatis tersinkron dari masing-masing modul asalnya.
                    </p>
                </div>
                <div class="flex items-center gap-2">
                    <a
                        href="/"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-slate-700 text-xs font-bold"
                    >
                        <ExternalLink class="w-3.5 h-3.5" />
                        <span>Lihat Beranda</span>
                    </a>
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] disabled:opacity-60 text-white text-xs font-bold shadow-xs cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                        <Save v-else class="w-4 h-4" />
                        <span>{{ form.processing ? 'Menyimpan...' : 'Simpan Pengaturan' }}</span>
                    </button>
                </div>
            </div>

            <!-- Master Toggle & Header -->
            <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-6 space-y-5">
                <div class="flex items-center justify-between p-4 rounded-xl bg-emerald-50/70 border border-emerald-200/80">
                    <div>
                        <span class="block text-sm font-extrabold text-[#024425]">
                            Tampilkan Bagian Grafik Statistik di Beranda
                        </span>
                        <span class="block text-xs text-slate-600">
                            Nonaktifkan jika sementara tidak ingin menampilkan blok statistik di halaman awal.
                        </span>
                    </div>
                    <label class="relative inline-flex items-center cursor-pointer shrink-0">
                        <input v-model="form.section_enabled" type="checkbox" class="sr-only peer" />
                        <div class="w-11 h-6 bg-slate-300 rounded-full peer peer-checked:after:translate-x-full after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-[#024425]" />
                    </label>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="space-y-1">
                        <label class="block text-xs font-bold text-slate-700">Label Atas (Eyebrow)</label>
                        <input v-model="form.eyebrow" type="text" class="w-full px-3.5 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="space-y-1">
                        <label class="block text-xs font-bold text-slate-700">Judul Bagian</label>
                        <input v-model="form.title" type="text" class="w-full px-3.5 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
                <div class="space-y-1">
                    <label class="block text-xs font-bold text-slate-700">Deskripsi Singkat</label>
                    <textarea v-model="form.subtitle" rows="2" class="w-full px-3.5 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                </div>
            </div>

            <!-- 4 Individual Chart Toggles -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-5">
                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-5 flex items-start justify-between gap-4">
                    <div class="space-y-1.5">
                        <div class="flex items-center gap-2">
                            <BarChart3 class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-sm font-extrabold text-slate-900">Visualisasi Tren Tahunan (Realisasi vs Target)</h3>
                        </div>
                        <p class="text-xs text-slate-500">
                            Menampilkan grafik perbandingan Realisasi vs Target per indikator pembangunan.
                        </p>
                        <Link href="/admin/capaian-pembangunan" class="inline-block text-[11px] font-bold text-[#006c3a] hover:underline">
                            Kelola sumber data di Admin Capaian Pembangunan →
                        </Link>
                    </div>
                    <input v-model="form.show_capaian_trend" type="checkbox" class="w-5 h-5 mt-1 rounded accent-[#024425] cursor-pointer shrink-0" />
                </div>

                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-5 flex items-start justify-between gap-4">
                    <div class="space-y-1.5">
                        <div class="flex items-center gap-2">
                            <TrendingDown class="w-4 h-4 text-amber-600" />
                            <h3 class="text-sm font-extrabold text-slate-900">Tren Penurunan Penduduk Miskin (P0)</h3>
                        </div>
                        <p class="text-xs text-slate-500">
                            Menampilkan grafik penurunan persentase penduduk miskin (P0) Kabupaten Pringsewu.
                        </p>
                        <Link href="/admin/kemiskinan" class="inline-block text-[11px] font-bold text-[#006c3a] hover:underline">
                            Kelola sumber data di Admin Kemiskinan →
                        </Link>
                    </div>
                    <input v-model="form.show_poverty_trend" type="checkbox" class="w-5 h-5 mt-1 rounded accent-[#024425] cursor-pointer shrink-0" />
                </div>

                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-5 flex items-start justify-between gap-4">
                    <div class="space-y-1.5">
                        <div class="flex items-center gap-2">
                            <Activity class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-sm font-extrabold text-slate-900">Tren Penurunan Prevalensi Stunting</h3>
                        </div>
                        <p class="text-xs text-slate-500">
                            Menampilkan grafik tren penurunan prevalensi stunting (SSGI vs Target) Kabupaten Pringsewu.
                        </p>
                        <Link href="/admin/stunting" class="inline-block text-[11px] font-bold text-[#006c3a] hover:underline">
                            Kelola sumber data di Admin Stunting →
                        </Link>
                    </div>
                    <input v-model="form.show_stunting_trend" type="checkbox" class="w-5 h-5 mt-1 rounded accent-[#024425] cursor-pointer shrink-0" />
                </div>

                <div class="bg-white rounded-xl border border-slate-200 shadow-2xs p-5 flex items-start justify-between gap-4">
                    <div class="space-y-1.5">
                        <div class="flex items-center gap-2">
                            <MapPin class="w-4 h-4 text-[#006c3a]" />
                            <h3 class="text-sm font-extrabold text-slate-900">Peta Spasial Tingkat Kemiskinan 9 Kecamatan</h3>
                        </div>
                        <p class="text-xs text-slate-500">
                            Menampilkan peta tematik interaktif tingkat kemiskinan 9 kecamatan Kabupaten Pringsewu.
                        </p>
                        <Link href="/admin/gis" class="inline-block text-[11px] font-bold text-[#006c3a] hover:underline">
                            Kelola sumber data di Admin WebGIS →
                        </Link>
                    </div>
                    <input v-model="form.show_poverty_map" type="checkbox" class="w-5 h-5 mt-1 rounded accent-[#024425] cursor-pointer shrink-0" />
                </div>
            </div>
        </form>
    </AdminLayout>
</template>

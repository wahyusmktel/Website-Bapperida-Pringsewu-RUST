<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Search,
    FileSpreadsheet,
    TrendingUp,
    AlertTriangle,
    Smartphone,
    Monitor,
    MapPin,
    Clock,
    Trash2,
    BarChart3,
    Filter,
} from 'lucide-vue-next';

interface KpiData {
    total_searches: number;
    unique_queries: number;
    zero_result_count: number;
    zero_result_rate: number;
    mobile_percent: number;
    desktop_percent: number;
    full_page_count: number;
    live_search_count: number;
}

interface KeywordStat {
    keyword: string;
    count: number;
    avg_results: number;
    zero_hits: number;
    last_searched_at: string;
}

interface DailyPoint {
    date: string;
    count: number;
}

interface SearchLogItem {
    id: string;
    query: string;
    normalized_query: string;
    results_count: number;
    search_source: string;
    ip_address: string;
    location_label: string;
    device_type: string;
    user_agent: string;
    created_at: string;
}

interface Props {
    kpi: KpiData;
    top_keywords: KeywordStat[];
    zero_keywords: KeywordStat[];
    daily_trend: DailyPoint[];
    logs: SearchLogItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Sistem & Keamanan' },
    { label: 'Analisa & Audit Pencarian' },
];

const filterQuery = ref('');
const filterSource = ref<'all' | 'full_page' | 'live_search' | 'zero'>('all');

const maxKeywordCount = computed(() =>
    Math.max(1, ...props.top_keywords.map((k) => k.count))
);

const maxDailyCount = computed(() =>
    Math.max(1, ...props.daily_trend.map((d) => d.count))
);

const filteredLogs = computed(() => {
    const q = filterQuery.value.trim().toLowerCase();
    return props.logs.filter((l) => {
        const mQ =
            !q ||
            l.query.toLowerCase().includes(q) ||
            l.ip_address.toLowerCase().includes(q) ||
            l.location_label.toLowerCase().includes(q) ||
            l.device_type.toLowerCase().includes(q);
        const mSrc =
            filterSource.value === 'all' ||
            (filterSource.value === 'zero' && l.results_count === 0) ||
            l.search_source === filterSource.value;
        return mQ && mSrc;
    });
});

const formatDateTime = (raw: string): string => {
    try {
        const d = new Date(raw);
        if (Number.isNaN(d.getTime())) return raw;
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'short',
            year: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
        }).format(d);
    } catch {
        return raw;
    }
};

const handleExportExcel = () => {
    window.location.href = '/admin/audit-pencarian/export-excel';
    notify.success(
        'Mengekspor Laporan Excel ISO',
        'File Excel 3-sheet (Ringkasan ISO, Analisa Kata Kunci & Log Lengkap) sedang diunduh.'
    );
};

const handleDelete = async (log: SearchLogItem) => {
    const ok = await confirmAction({
        title: 'Hapus Log Pencarian?',
        text: `Log query "${log.query}" akan dihapus secara soft-delete dan tetap tercatat di Audit Trail ISO.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/audit-pencarian/${log.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Log Dihapus', 'Entri log pencarian berhasil dihapus.');
        },
    });
};
</script>

<template>
    <Head title="Analisa & Audit Pencarian - Admin BAPPERIDA" />

    <AdminLayout title="Analisa & Audit Pencarian" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Top Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Sistem &amp; Keamanan • Audit IT ISO
                    </span>
                    <h1 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Analisa &amp; Audit Pencarian Pengunjung
                    </h1>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Pantau seluruh kata kunci yang dicari masyarakat, identifikasi celah konten (zero-result), lokasi IP, perangkat, serta ekspor laporan Excel terstruktur.
                    </p>
                </div>
                <button
                    type="button"
                    class="nav-gloss inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-xs transition-colors cursor-pointer shrink-0"
                    @click="handleExportExcel"
                >
                    <FileSpreadsheet class="w-4 h-4 text-emerald-200" />
                    <span>Export Excel Analisa ISO (.xls)</span>
                </button>
            </div>

            <!-- KPI Cards -->
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-5 space-y-1.5">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-bold text-slate-500">Total Pencarian</span>
                        <Search class="w-4 h-4 text-[#006c3a]" />
                    </div>
                    <p class="text-2xl font-extrabold text-[#024425] tabular-nums">
                        {{ props.kpi.total_searches.toLocaleString('id-ID') }}
                    </p>
                    <p class="text-[11px] text-slate-500">
                        {{ props.kpi.full_page_count }} halaman penuh • {{ props.kpi.live_search_count }} live search
                    </p>
                </div>

                <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-5 space-y-1.5">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-bold text-slate-500">Kata Kunci Unik</span>
                        <TrendingUp class="w-4 h-4 text-emerald-600" />
                    </div>
                    <p class="text-2xl font-extrabold text-slate-900 tabular-nums">
                        {{ props.kpi.unique_queries.toLocaleString('id-ID') }}
                    </p>
                    <p class="text-[11px] text-slate-500">
                        Ragam topik yang dicari warga
                    </p>
                </div>

                <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-5 space-y-1.5">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-bold text-slate-500">Tanpa Hasil (Content Gap)</span>
                        <AlertTriangle class="w-4 h-4 text-amber-600" />
                    </div>
                    <p class="text-2xl font-extrabold text-rose-700 tabular-nums">
                        {{ props.kpi.zero_result_count.toLocaleString('id-ID') }}
                        <span class="text-xs font-bold text-slate-400">({{ props.kpi.zero_result_rate }}%)</span>
                    </p>
                    <p class="text-[11px] text-slate-500">
                        Peluang penambahan konten baru
                    </p>
                </div>

                <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-5 space-y-1.5">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-bold text-slate-500">Distribusi Perangkat</span>
                        <Smartphone class="w-4 h-4 text-[#006c3a]" />
                    </div>
                    <div class="flex items-baseline gap-3">
                        <span class="text-xl font-extrabold text-[#024425] tabular-nums">
                            {{ props.kpi.desktop_percent }}% <span class="text-[11px] font-semibold text-slate-500">Desktop</span>
                        </span>
                        <span class="text-sm font-bold text-emerald-700 tabular-nums">
                            {{ props.kpi.mobile_percent }}% <span class="text-[11px] font-semibold text-slate-500">Mobile</span>
                        </span>
                    </div>
                    <div class="w-full h-2 rounded-full bg-slate-100 overflow-hidden flex">
                        <div class="bg-[#024425] h-full" :style="{ width: `${props.kpi.desktop_percent}%` }" />
                        <div class="bg-emerald-400 h-full" :style="{ width: `${props.kpi.mobile_percent}%` }" />
                    </div>
                </div>
            </div>

            <!-- Analytics Grid: Top Keywords + Zero-Result Content Gap -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                <!-- Top Keywords -->
                <div class="lg:col-span-7 bg-white rounded-xl border border-slate-200/90 shadow-2xs p-6 space-y-4">
                    <div class="flex items-center justify-between border-b border-slate-100 pb-3">
                        <div class="flex items-center gap-2">
                            <BarChart3 class="w-4 h-4 text-[#006c3a]" />
                            <h2 class="text-sm font-extrabold text-[#024425]">
                                Kata Kunci Paling Banyak Dicari (Top 15)
                            </h2>
                        </div>
                        <span class="text-[11px] font-semibold text-slate-400">Frekuensi &amp; Rata-rata Hasil</span>
                    </div>

                    <div v-if="props.top_keywords.length > 0" class="space-y-3">
                        <div
                            v-for="(kw, idx) in props.top_keywords"
                            :key="kw.keyword"
                            class="space-y-1"
                        >
                            <div class="flex items-center justify-between gap-3 text-xs">
                                <div class="flex items-center gap-2 min-w-0">
                                    <span class="w-5 h-5 rounded-sm bg-emerald-50 text-[#024425] font-extrabold text-[10px] flex items-center justify-center shrink-0">
                                        {{ idx + 1 }}
                                    </span>
                                    <span class="font-bold text-slate-800 truncate">{{ kw.keyword }}</span>
                                </div>
                                <div class="flex items-center gap-3 shrink-0 tabular-nums">
                                    <span class="text-[11px] text-slate-500">~{{ kw.avg_results }} hasil</span>
                                    <span class="font-extrabold text-[#024425] bg-emerald-50 px-2 py-0.5 rounded-md">
                                        {{ kw.count }}x
                                    </span>
                                </div>
                            </div>
                            <div class="w-full h-1.5 rounded-full bg-slate-100 overflow-hidden">
                                <div
                                    class="h-full rounded-full bg-gradient-to-r from-[#024425] to-[#006c3a]"
                                    :style="{ width: `${Math.max(8, (kw.count / maxKeywordCount) * 100)}%` }"
                                />
                            </div>
                        </div>
                    </div>
                    <p v-else class="text-xs text-slate-400 text-center py-8">
                        Belum ada data pencarian pengunjung yang tercatat.
                    </p>
                </div>

                <!-- Right Column: Content Gap + Daily Trend -->
                <div class="lg:col-span-5 space-y-6">
                    <!-- Content Gap (Zero Result) -->
                    <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-6 space-y-4">
                        <div class="flex items-center gap-2 border-b border-slate-100 pb-3">
                            <AlertTriangle class="w-4 h-4 text-rose-600" />
                            <h2 class="text-sm font-extrabold text-slate-900">
                                Pencarian Tanpa Hasil (Content Gap)
                            </h2>
                        </div>
                        <div v-if="props.zero_keywords.length > 0" class="space-y-2">
                            <div
                                v-for="zk in props.zero_keywords"
                                :key="zk.keyword"
                                class="flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-rose-50/70 border border-rose-200/70 text-xs"
                            >
                                <span class="font-bold text-rose-900 truncate">{{ zk.keyword }}</span>
                                <span class="text-[11px] font-extrabold text-rose-700 shrink-0 tabular-nums">
                                    {{ zk.zero_hits }}x (0 hasil)
                                </span>
                            </div>
                        </div>
                        <p v-else class="text-xs text-slate-500 py-4 text-center">
                            Semua kata kunci yang dicari pengunjung sejauh ini berhasil menemukan hasil relevan.
                        </p>
                    </div>

                    <!-- Daily Trend -->
                    <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-6 space-y-4">
                        <div class="flex items-center justify-between border-b border-slate-100 pb-3">
                            <h2 class="text-sm font-extrabold text-[#024425]">Tren Pencarian Harian</h2>
                            <span class="text-[11px] text-slate-400">14 hari aktif terakhir</span>
                        </div>
                        <div v-if="props.daily_trend.length > 0" class="flex items-end gap-1.5 h-32 pt-2">
                            <div
                                v-for="pt in props.daily_trend"
                                :key="pt.date"
                                class="flex-1 flex flex-col items-center justify-end gap-1 h-full group"
                                :title="`${pt.date}: ${pt.count} pencarian`"
                            >
                                <span class="text-[10px] font-bold text-[#024425] tabular-nums">{{ pt.count }}</span>
                                <div
                                    class="w-full rounded-t-sm bg-[#006c3a] group-hover:bg-[#024425] transition-colors"
                                    :style="{ height: `${Math.max(10, (pt.count / maxDailyCount) * 100)}%` }"
                                />
                                <span class="text-[9px] text-slate-400 font-mono truncate max-w-full">
                                    {{ pt.date.slice(5) }}
                                </span>
                            </div>
                        </div>
                        <p v-else class="text-xs text-slate-400 text-center py-6">Belum ada tren harian.</p>
                    </div>
                </div>
            </div>

            <!-- Detailed Audit Table -->
            <div class="bg-white rounded-xl border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="p-5 border-b border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div>
                        <h2 class="text-sm font-extrabold text-[#024425]">
                            Riwayat Detail Audit Pencarian ({{ filteredLogs.length }})
                        </h2>
                        <p class="text-[11px] text-slate-500">
                            Mencatat waktu, kata kunci, sumber pencarian, jumlah hasil, IP Address, lokasi jaringan, dan perangkat pengunjung.
                        </p>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="filterQuery"
                                type="text"
                                placeholder="Filter query / IP / lokasi..."
                                class="pl-8 pr-3 py-1.5 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="inline-flex items-center gap-1.5">
                            <Filter class="w-3.5 h-3.5 text-slate-400" />
                            <select
                                v-model="filterSource"
                                class="px-2.5 py-1.5 rounded-lg border border-slate-300 text-xs bg-white outline-none focus:border-[#006c3a]"
                            >
                                <option value="all">Semua Sumber</option>
                                <option value="full_page">Halaman Penuh</option>
                                <option value="live_search">Live Search</option>
                                <option value="zero">Tanpa Hasil (0)</option>
                            </select>
                        </div>
                    </div>
                </div>

                <div class="overflow-x-auto">
                    <table class="w-full text-left border-collapse text-xs">
                        <thead>
                            <tr class="bg-slate-50 border-b border-slate-200 text-[11px] font-extrabold uppercase tracking-wider text-slate-600">
                                <th class="py-3 px-4">Waktu (WIB)</th>
                                <th class="py-3 px-4">Kata Kunci</th>
                                <th class="py-3 px-4">Sumber</th>
                                <th class="py-3 px-4 text-center">Hasil</th>
                                <th class="py-3 px-4">IP Address &amp; Lokasi</th>
                                <th class="py-3 px-4">Perangkat</th>
                                <th class="py-3 px-4 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-100">
                            <tr
                                v-for="log in filteredLogs"
                                :key="log.id"
                                class="hover:bg-emerald-50/35 transition-colors"
                            >
                                <td class="py-3 px-4 whitespace-nowrap text-slate-600 font-mono text-[11px]">
                                    <span class="inline-flex items-center gap-1.5">
                                        <Clock class="w-3 h-3 text-slate-400" />
                                        {{ formatDateTime(log.created_at) }}
                                    </span>
                                </td>
                                <td class="py-3 px-4 font-bold text-slate-900">
                                    {{ log.query }}
                                </td>
                                <td class="py-3 px-4 whitespace-nowrap">
                                    <span
                                        :class="[
                                            log.search_source === 'live_search'
                                                ? 'bg-sky-50 text-sky-700 border-sky-200'
                                                : 'bg-emerald-50 text-[#024425] border-emerald-200',
                                            'px-2 py-0.5 rounded-md border text-[10px] font-bold',
                                        ]"
                                    >
                                        {{ log.search_source === 'live_search' ? 'Live Search' : 'Halaman Penuh' }}
                                    </span>
                                </td>
                                <td class="py-3 px-4 text-center tabular-nums">
                                    <span
                                        :class="[
                                            log.results_count === 0
                                                ? 'bg-rose-50 text-rose-700 border-rose-200'
                                                : 'bg-slate-100 text-slate-800 border-slate-200',
                                            'px-2 py-0.5 rounded-md border text-[11px] font-extrabold',
                                        ]"
                                    >
                                        {{ log.results_count }}
                                    </span>
                                </td>
                                <td class="py-3 px-4">
                                    <div class="font-mono text-[11px] font-bold text-slate-700">{{ log.ip_address }}</div>
                                    <div class="text-[11px] text-slate-500 flex items-center gap-1">
                                        <MapPin class="w-3 h-3 text-[#006c3a] shrink-0" />
                                        <span class="truncate max-w-[220px]">{{ log.location_label }}</span>
                                    </div>
                                </td>
                                <td class="py-3 px-4 whitespace-nowrap text-slate-600">
                                    <span class="inline-flex items-center gap-1">
                                        <Smartphone v-if="log.device_type === 'Mobile' || log.device_type === 'Tablet'" class="w-3.5 h-3.5 text-[#006c3a]" />
                                        <Monitor v-else class="w-3.5 h-3.5 text-slate-400" />
                                        <span>{{ log.device_type }}</span>
                                    </span>
                                </td>
                                <td class="py-3 px-4 text-right">
                                    <button
                                        type="button"
                                        title="Hapus log"
                                        class="p-1.5 rounded-md text-slate-400 hover:text-rose-600 hover:bg-rose-50 transition-colors cursor-pointer"
                                        @click="handleDelete(log)"
                                    >
                                        <Trash2 class="w-3.5 h-3.5" />
                                    </button>
                                </td>
                            </tr>
                            <tr v-if="filteredLogs.length === 0">
                                <td colspan="7" class="py-10 text-center text-slate-400">
                                    Tidak ada log audit pencarian yang cocok dengan filter.
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    </AdminLayout>
</template>

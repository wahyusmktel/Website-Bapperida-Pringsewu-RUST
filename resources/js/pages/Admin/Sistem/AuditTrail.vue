<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import {
    ShieldCheck,
    ShieldAlert,
    KeyRound,
    Globe,
    Search,
    FileSpreadsheet,
    RotateCcw,
    Eye,
    X,
    ChevronLeft,
    ChevronRight,
    Clock,
    Filter,
} from 'lucide-vue-next';

interface AuditLogRow {
    id: string;
    action: string;
    risk_level: 'Tinggi' | 'Sedang' | 'Normal';
    category: string;
    description: string;
    actor_name: string;
    actor_email: string;
    actor_role: string;
    ip_address: string;
    user_agent: string;
    properties: Record<string, unknown> | null;
    created_at: string;
}

interface Props {
    logs: AuditLogRow[];
    pagination: {
        current_page: number;
        last_page: number;
        per_page: number;
        total: number;
        from: number;
        to: number;
    };
    filters: {
        q: string;
        category: string;
        date_from: string;
        date_to: string;
        per_page: number;
    };
    kpi: {
        total_logs: number;
        filtered_count: number;
        security_alerts: number;
        auth_events: number;
        unique_ips: number;
        today_count: number;
    };
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Sistem & Keamanan' },
    { label: 'Audit Trail' },
];

const searchQ = ref(props.filters.q || '');
const category = ref(props.filters.category || 'all');
const dateFrom = ref(props.filters.date_from || '');
const dateTo = ref(props.filters.date_to || '');
const perPage = ref(props.filters.per_page || 20);
const selectedLog = ref<AuditLogRow | null>(null);

const buildQueryParams = (pageNum = 1) => {
    const params: Record<string, string | number> = {
        page: pageNum,
        per_page: perPage.value,
    };
    if (searchQ.value.trim()) params.q = searchQ.value.trim();
    if (category.value !== 'all') params.category = category.value;
    if (dateFrom.value) params.date_from = dateFrom.value;
    if (dateTo.value) params.date_to = dateTo.value;
    return params;
};

const applyFilter = (pageNum = 1) => {
    router.get('/admin/audit-trail', buildQueryParams(pageNum), {
        preserveState: true,
        preserveScroll: true,
    });
};

const resetFilter = () => {
    searchQ.value = '';
    category.value = 'all';
    dateFrom.value = '';
    dateTo.value = '';
    perPage.value = 20;
    router.get('/admin/audit-trail', {}, { preserveState: true, preserveScroll: true });
};

const exportExcelUrl = computed(() => {
    const qs = new URLSearchParams();
    if (searchQ.value.trim()) qs.set('q', searchQ.value.trim());
    if (category.value !== 'all') qs.set('category', category.value);
    if (dateFrom.value) qs.set('date_from', dateFrom.value);
    if (dateTo.value) qs.set('date_to', dateTo.value);
    const queryStr = qs.toString();
    return queryStr ? `/admin/audit-trail/export-excel?${queryStr}` : '/admin/audit-trail/export-excel';
});

const visiblePages = computed(() => {
    const cur = props.pagination.current_page;
    const last = props.pagination.last_page;
    const pages: number[] = [];
    const start = Math.max(1, cur - 2);
    const end = Math.min(last, cur + 2);
    for (let i = start; i <= end; i++) {
        pages.push(i);
    }
    return pages;
});

const formatWib = (iso: string) => {
    try {
        const d = new Date(iso);
        return (
            new Intl.DateTimeFormat('id-ID', {
                timeZone: 'Asia/Jakarta',
                day: '2-digit',
                month: 'short',
                year: 'numeric',
                hour: '2-digit',
                minute: '2-digit',
                second: '2-digit',
            }).format(d) + ' WIB'
        );
    } catch {
        return iso;
    }
};

const riskBadgeClass = (risk: string) => {
    if (risk === 'Tinggi') return 'bg-rose-50 text-rose-700 border-rose-200';
    if (risk === 'Sedang') return 'bg-amber-50 text-amber-800 border-amber-200';
    return 'bg-emerald-50 text-[#024425] border-emerald-200';
};

const roleLabel = (role: string) => {
    const map: Record<string, string> = {
        super_admin: 'Super Admin',
        admin_kecamatan: 'Admin Kecamatan',
        admin_pekon: 'Admin Pekon',
        pengelola_sppg: 'Pengelola SPPG',
        system: 'Sistem',
    };
    return map[role] || role;
};
</script>

<template>
    <Head title="Audit Trail Keamanan ISO - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Audit Trail" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Sistem &amp; Keamanan — Standar Audit ISO 27001 / SPBE
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Audit Trail &amp; Log Keamanan Sistem
                    </h2>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Rekaman lengkap seluruh aktivitas otentikasi, perubahan data, dan deteksi ancaman keamanan portal.
                    </p>
                </div>

                <a
                    :href="exportExcelUrl"
                    class="nav-gloss inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-xs transition-colors shrink-0 cursor-pointer"
                >
                    <FileSpreadsheet class="w-4 h-4" />
                    <span>Export Excel Audit ISO</span>
                </a>
            </div>

            <!-- KPI Keamanan -->
            <section class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Total Log Tercatat</span>
                        <span class="w-8 h-8 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <ShieldCheck class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-2.5 text-2xl font-extrabold text-slate-900 tabular-nums">{{ kpi.total_logs.toLocaleString('id-ID') }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">{{ kpi.today_count }} aktivitas hari ini</p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Peringatan Keamanan</span>
                        <span class="w-8 h-8 rounded-sm bg-rose-50 text-rose-600 flex items-center justify-center">
                            <ShieldAlert class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-2.5 text-2xl font-extrabold text-rose-700 tabular-nums">{{ kpi.security_alerts.toLocaleString('id-ID') }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Gagal login, bot, atau blokir 403</p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Event Otentikasi</span>
                        <span class="w-8 h-8 rounded-sm bg-emerald-50 text-[#006c3a] flex items-center justify-center">
                            <KeyRound class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-2.5 text-2xl font-extrabold text-slate-900 tabular-nums">{{ kpi.auth_events.toLocaleString('id-ID') }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Login, logout &amp; sesi pengguna</p>
                </div>

                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <span class="text-xs font-semibold text-slate-500">Alamat IP Unik</span>
                        <span class="w-8 h-8 rounded-sm bg-slate-100 text-slate-700 flex items-center justify-center">
                            <Globe class="w-4 h-4" />
                        </span>
                    </div>
                    <p class="mt-2.5 text-2xl font-extrabold text-slate-900 tabular-nums">{{ kpi.unique_ips.toLocaleString('id-ID') }}</p>
                    <p class="text-[11px] text-slate-500 mt-0.5">Sumber jaringan berbeda</p>
                </div>
            </section>

            <!-- Filter Bar -->
            <section class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                <form @submit.prevent="applyFilter(1)" class="grid grid-cols-1 md:grid-cols-12 gap-3 items-end">
                    <div class="md:col-span-4">
                        <label class="block text-[11px] font-bold text-slate-600 mb-1">Cari Aksi, Aktor, Deskripsi, atau IP</label>
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="searchQ"
                                type="text"
                                placeholder="Contoh: login, 127.0.0.1, super admin..."
                                class="w-full pl-8 pr-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-[11px] font-bold text-slate-600 mb-1">Kategori Log</label>
                        <select v-model="category" class="w-full px-2.5 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="all">Semua Kategori</option>
                            <option value="security">Peringatan &amp; Sensitif</option>
                            <option value="auth">Otentikasi &amp; Sesi</option>
                            <option value="users">Pengguna &amp; Profil</option>
                            <option value="services">Layanan &amp; Audit</option>
                            <option value="content">Konten &amp; Sistem</option>
                        </select>
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-[11px] font-bold text-slate-600 mb-1">Dari Tanggal</label>
                        <input v-model="dateFrom" type="date" class="w-full px-2.5 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-[11px] font-bold text-slate-600 mb-1">Sampai Tanggal</label>
                        <input v-model="dateTo" type="date" class="w-full px-2.5 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2 flex items-center gap-2">
                        <button
                            type="submit"
                            class="flex-1 inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        >
                            <Filter class="w-3.5 h-3.5" />
                            <span>Filter</span>
                        </button>
                        <button
                            type="button"
                            title="Reset Filter"
                            class="p-2 rounded-md border border-slate-300 bg-white hover:bg-slate-50 text-slate-600 cursor-pointer"
                            @click="resetFilter"
                        >
                            <RotateCcw class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </form>
            </section>

            <!-- Tabel Audit Trail -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <div class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Rekaman Audit ({{ pagination.total.toLocaleString('id-ID') }} Baris)
                    </div>
                    <div class="flex items-center gap-2 text-xs text-slate-500">
                        <span>Tampilkan:</span>
                        <select
                            v-model.number="perPage"
                            @change="applyFilter(1)"
                            class="px-2 py-1 rounded-xs border border-slate-200 bg-white text-xs font-semibold text-slate-700"
                        >
                            <option :value="15">15</option>
                            <option :value="20">20</option>
                            <option :value="50">50</option>
                            <option :value="100">100</option>
                        </select>
                        <span>/ halaman</span>
                    </div>
                </div>

                <div class="overflow-x-auto">
                    <table class="w-full text-left border-collapse text-xs">
                        <thead>
                            <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                <th class="py-2.5 px-4 whitespace-nowrap">Waktu (WIB)</th>
                                <th class="py-2.5 px-4 whitespace-nowrap">Risiko &amp; Aksi</th>
                                <th class="py-2.5 px-4">Aktor</th>
                                <th class="py-2.5 px-4">Deskripsi Aktivitas</th>
                                <th class="py-2.5 px-4 whitespace-nowrap">IP Address</th>
                                <th class="py-2.5 px-4 text-right whitespace-nowrap">Detail</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-100">
                            <tr v-for="item in logs" :key="item.id" class="hover:bg-slate-50/70">
                                <td class="py-3 px-4 whitespace-nowrap text-[11px] font-mono text-slate-600">
                                    <div class="inline-flex items-center gap-1.5">
                                        <Clock class="w-3 h-3 text-slate-400 shrink-0" />
                                        <span>{{ formatWib(item.created_at) }}</span>
                                    </div>
                                </td>
                                <td class="py-3 px-4 whitespace-nowrap">
                                    <div class="flex flex-col items-start gap-1">
                                        <span
                                            :class="riskBadgeClass(item.risk_level)"
                                            class="inline-block px-2 py-0.5 rounded-xs border text-[10px] font-extrabold uppercase"
                                        >
                                            {{ item.risk_level }}
                                        </span>
                                        <code class="text-[10px] text-slate-600 font-mono">{{ item.action }}</code>
                                    </div>
                                </td>
                                <td class="py-3 px-4">
                                    <div class="font-bold text-slate-900">{{ item.actor_name }}</div>
                                    <div class="text-[10px] text-slate-500">{{ roleLabel(item.actor_role) }}</div>
                                </td>
                                <td class="py-3 px-4 text-slate-700 max-w-md leading-relaxed">
                                    {{ item.description }}
                                </td>
                                <td class="py-3 px-4 whitespace-nowrap font-mono text-[11px] text-slate-600">
                                    {{ item.ip_address }}
                                </td>
                                <td class="py-3 px-4 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-emerald-200 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white text-[11px] font-bold cursor-pointer transition-colors"
                                        @click="selectedLog = item"
                                    >
                                        <Eye class="w-3 h-3" />
                                        <span>Detail</span>
                                    </button>
                                </td>
                            </tr>
                            <tr v-if="logs.length === 0">
                                <td colspan="6" class="py-10 text-center text-xs text-slate-400">
                                    Tidak ada catatan audit trail yang sesuai dengan filter pencarian.
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <!-- Paginasi -->
                <div class="px-5 py-3.5 border-t border-slate-100 bg-slate-50/60 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div class="text-xs text-slate-600">
                        Menampilkan <strong class="text-slate-900">{{ pagination.from }}–{{ pagination.to }}</strong> dari
                        <strong class="text-slate-900">{{ pagination.total.toLocaleString('id-ID') }}</strong> rekaman audit
                    </div>

                    <div class="flex items-center gap-1">
                        <button
                            type="button"
                            :disabled="pagination.current_page <= 1"
                            @click="applyFilter(pagination.current_page - 1)"
                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white text-xs font-semibold text-slate-700 hover:bg-slate-100 disabled:opacity-40 cursor-pointer disabled:cursor-not-allowed"
                        >
                            <ChevronLeft class="w-3.5 h-3.5" />
                            <span>Sebelumnya</span>
                        </button>

                        <button
                            v-for="p in visiblePages"
                            :key="p"
                            type="button"
                            @click="applyFilter(p)"
                            class="min-w-8 px-2.5 py-1.5 rounded-xs border text-xs font-bold cursor-pointer transition-colors"
                            :class="
                                p === pagination.current_page
                                    ? 'bg-[#024425] text-white border-[#024425]'
                                    : 'bg-white text-slate-700 border-slate-200 hover:bg-emerald-50'
                            "
                        >
                            {{ p }}
                        </button>

                        <button
                            type="button"
                            :disabled="pagination.current_page >= pagination.last_page"
                            @click="applyFilter(pagination.current_page + 1)"
                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white text-xs font-semibold text-slate-700 hover:bg-slate-100 disabled:opacity-40 cursor-pointer disabled:cursor-not-allowed"
                        >
                            <span>Berikutnya</span>
                            <ChevronRight class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </div>
            </section>
        </div>

        <!-- Modal Detail Log Audit -->
        <Teleport to="body">
            <div v-if="selectedLog" class="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4">
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-2xl overflow-hidden">
                    <div class="px-5 py-4 bg-[#024425] text-white flex items-center justify-between">
                        <div>
                            <span class="text-[10px] font-bold uppercase tracking-wider text-emerald-300">Rincian Audit Trail ISO</span>
                            <h3 class="text-sm font-extrabold">{{ selectedLog.action }}</h3>
                        </div>
                        <button type="button" class="p-1 text-emerald-200 hover:text-white cursor-pointer" @click="selectedLog = null">
                            <X class="w-5 h-5" />
                        </button>
                    </div>
                    <div class="p-5 space-y-4 max-h-[75vh] overflow-y-auto text-xs">
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                <span class="text-[10px] font-bold uppercase text-slate-400 block">Waktu Kejadian</span>
                                <span class="font-mono font-bold text-slate-800">{{ formatWib(selectedLog.created_at) }}</span>
                            </div>
                            <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                <span class="text-[10px] font-bold uppercase text-slate-400 block">Tingkat Risiko</span>
                                <span :class="riskBadgeClass(selectedLog.risk_level)" class="inline-block mt-0.5 px-2 py-0.5 rounded-xs border text-[10px] font-extrabold">
                                    {{ selectedLog.risk_level }}
                                </span>
                            </div>
                            <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                <span class="text-[10px] font-bold uppercase text-slate-400 block">Aktor &amp; Role</span>
                                <span class="font-bold text-slate-900">{{ selectedLog.actor_name }}</span>
                                <span class="block text-[11px] text-slate-500">{{ selectedLog.actor_email }} ({{ roleLabel(selectedLog.actor_role) }})</span>
                            </div>
                            <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                <span class="text-[10px] font-bold uppercase text-slate-400 block">IP Address</span>
                                <span class="font-mono font-bold text-slate-800">{{ selectedLog.ip_address }}</span>
                            </div>
                        </div>

                        <div>
                            <span class="text-[10px] font-bold uppercase text-slate-400 block mb-1">Deskripsi Aktivitas</span>
                            <p class="p-3 rounded-sm bg-slate-50 border border-slate-200/80 text-slate-800 leading-relaxed">
                                {{ selectedLog.description }}
                            </p>
                        </div>

                        <div>
                            <span class="text-[10px] font-bold uppercase text-slate-400 block mb-1">User-Agent / Perangkat</span>
                            <p class="p-3 rounded-sm bg-slate-50 border border-slate-200/80 font-mono text-[11px] text-slate-600 break-all">
                                {{ selectedLog.user_agent }}
                            </p>
                        </div>

                        <div>
                            <span class="text-[10px] font-bold uppercase text-slate-400 block mb-1">Metadata Tambahan (JSON)</span>
                            <pre class="p-3 rounded-sm bg-slate-900 text-emerald-300 font-mono text-[11px] overflow-x-auto">{{ selectedLog.properties ? JSON.stringify(selectedLog.properties, null, 2) : 'Tidak ada metadata tambahan.' }}</pre>
                        </div>
                    </div>
                    <div class="px-5 py-3 border-t border-slate-100 bg-slate-50 flex justify-end">
                        <button
                            type="button"
                            class="px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="selectedLog = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </AdminLayout>
</template>

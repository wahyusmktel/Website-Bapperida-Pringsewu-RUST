<script setup lang="ts">
import { ref } from 'vue';
import { Head, router } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    MessageSquareHeart,
    CheckCircle2,
    PauseCircle,
    Trash2,
    ExternalLink,
} from 'lucide-vue-next';

interface IkmResponseItem {
    id: string;
    respondent_name: string;
    gender: string;
    age_group: string;
    education: string;
    occupation: string;
    service_type: string;
    ikm_score: number;
    feedback: string | null;
    survey_year: number;
    is_verified: boolean;
    created_at: string;
}

interface IkmSummary {
    total_respondents: number;
    ikm_score: number;
    grade: string;
    grade_label: string;
    elements: { code: string; label: string; nrr: number; score: number }[];
}

interface Props {
    responses: IkmResponseItem[];
    summary: IkmSummary;
}

defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Layanan & Audit' },
    { label: 'Survei IKM' },
];

const togglingId = ref<string | null>(null);

const toggleVerify = (r: IkmResponseItem) => {
    if (togglingId.value) return;
    togglingId.value = r.id;
    router.patch(
        `/admin/ikm/${r.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () =>
                notify.info(
                    'Status Diperbarui',
                    r.is_verified ? 'Responden disembunyikan dari kalkulasi IKM.' : 'Responden diverifikasi.'
                ),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const deleteResponse = async (r: IkmResponseItem) => {
    const ok = await confirmAction({
        title: 'Hapus Responden Survei IKM?',
        text: `Data penilaian dari "${r.respondent_name}" akan dihapus (soft-delete) dan nilai IKM akan dihitung ulang.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/ikm/${r.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Data Dihapus', 'Responden IKM berhasil dihapus.'),
    });
};
</script>

<template>
    <Head title="Survei IKM - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Survei Kepuasan Masyarakat (IKM)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Rekapitulasi &amp; Moderasi Survei IKM (PermenPAN-RB 14/2017)
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Pantau nilai Indeks Kepuasan Masyarakat real-time, rata-rata 9 unsur pelayanan, serta kelola tanggapan responden.
                    </p>
                </div>
                <a
                    href="/ikm"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <MessageSquareHeart class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Live KPI Summary -->
            <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <span class="block text-[10px] font-extrabold uppercase text-slate-400">Nilai IKM Terverifikasi</span>
                    <span class="block text-2xl font-extrabold text-[#024425] tabular-nums mt-1">{{ summary.ikm_score }} / 100</span>
                </div>
                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <span class="block text-[10px] font-extrabold uppercase text-slate-400">Mutu Pelayanan</span>
                    <span class="block text-xl font-extrabold text-[#006c3a] mt-1">{{ summary.grade }} — {{ summary.grade_label }}</span>
                </div>
                <div class="bg-white rounded-md border border-slate-200/90 p-4 shadow-2xs">
                    <span class="block text-[10px] font-extrabold uppercase text-slate-400">Responden Terverifikasi</span>
                    <span class="block text-2xl font-extrabold text-slate-900 tabular-nums mt-1">{{ summary.total_respondents }} Orang</span>
                </div>
            </div>

            <!-- 9 Unsur Grid -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-3">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                    Ringkasan Skor 9 Unsur Pelayanan (U1 – U9)
                </h3>
                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                    <div
                        v-for="el in summary.elements"
                        :key="el.code"
                        class="rounded-sm bg-slate-50 border border-slate-200/80 p-3 flex items-center justify-between gap-2"
                    >
                        <div class="min-w-0">
                            <span class="text-[10px] font-extrabold text-[#006c3a]">{{ el.code }}</span>
                            <div class="text-xs font-bold text-slate-800 truncate">{{ el.label }}</div>
                        </div>
                        <span class="text-sm font-extrabold text-[#024425] tabular-nums shrink-0">{{ el.score }}</span>
                    </div>
                </div>
            </section>

            <!-- Daftar Responden -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Tanggapan Responden ({{ responses.length }})
                    </h3>
                </div>
                <ul class="divide-y divide-slate-100">
                    <li
                        v-for="r in responses"
                        :key="r.id"
                        class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70"
                    >
                        <div class="space-y-1 min-w-0">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold tabular-nums">
                                    Skor {{ r.ikm_score }}
                                </span>
                                <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                    {{ r.service_type }}
                                </span>
                                <span class="text-[10px] text-slate-500 font-semibold">
                                    {{ r.gender === 'P' ? 'Perempuan' : 'Laki-laki' }} • {{ r.age_group }} th • {{ r.education }} • {{ r.occupation }}
                                </span>
                                <span
                                    :class="[
                                        r.is_verified
                                            ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                            : 'bg-slate-100 text-slate-500 border-slate-200',
                                        'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                    ]"
                                >
                                    <CheckCircle2 v-if="r.is_verified" class="w-2.5 h-2.5 text-[#006c3a]" />
                                    <PauseCircle v-else class="w-2.5 h-2.5" />
                                    <span>{{ r.is_verified ? 'Terverifikasi' : 'Disembunyikan' }}</span>
                                </span>
                            </div>
                            <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ r.respondent_name }}</h4>
                            <p v-if="r.feedback" class="text-[11px] text-slate-600 italic">“{{ r.feedback }}”</p>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button
                                type="button"
                                :disabled="togglingId === r.id"
                                class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                @click="toggleVerify(r)"
                            >
                                {{ r.is_verified ? 'Sembunyikan' : 'Verifikasi' }}
                            </button>
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                @click="deleteResponse(r)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>

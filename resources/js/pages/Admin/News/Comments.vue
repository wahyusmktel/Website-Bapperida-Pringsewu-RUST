<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    MessageSquare,
    CheckCircle2,
    XCircle,
    Clock,
    Trash2,
    Search,
    CornerDownRight,
    ExternalLink,
    Loader2,
    Mail,
    Globe,
} from 'lucide-vue-next';

interface AdminCommentItem {
    id: string;
    article_id: string;
    article_title: string;
    article_slug: string;
    parent_id: string | null;
    author_name: string;
    author_email: string;
    body: string;
    status: 'pending' | 'approved' | 'rejected' | string;
    ip_address: string | null;
    created_at: string;
}

interface Props {
    comments: AdminCommentItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Moderasi Komentar' },
];

const statusFilter = ref<'all' | 'pending' | 'approved' | 'rejected'>('all');
const searchQuery = ref('');
const processingId = ref<string | null>(null);

const counts = computed(() => {
    let pending = 0;
    let approved = 0;
    let rejected = 0;
    for (const c of props.comments) {
        if (c.status === 'pending') pending++;
        else if (c.status === 'approved') approved++;
        else if (c.status === 'rejected') rejected++;
    }
    return {
        all: props.comments.length,
        pending,
        approved,
        rejected,
    };
});

const filteredComments = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.comments.filter((c) => {
        const matchStatus = statusFilter.value === 'all' || c.status === statusFilter.value;
        const matchQuery =
            !q ||
            c.author_name.toLowerCase().includes(q) ||
            c.author_email.toLowerCase().includes(q) ||
            c.body.toLowerCase().includes(q) ||
            c.article_title.toLowerCase().includes(q);
        return matchStatus && matchQuery;
    });
});

const formatDateTime = (iso: string): string => {
    try {
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'short',
            year: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
        }).format(new Date(iso)) + ' WIB';
    } catch {
        return iso;
    }
};

const handleApprove = (comment: AdminCommentItem) => {
    if (processingId.value) return;
    processingId.value = comment.id;

    router.patch(
        `/admin/komentar/${comment.id}/approve`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Komentar Disetujui', `Komentar dari ${comment.author_name} kini tampil di halaman berita.`);
            },
            onError: () => {
                notify.error('Gagal Menyetujui', 'Terjadi kendala saat menyetujui komentar.');
            },
            onFinish: () => {
                processingId.value = null;
            },
        }
    );
};

const handleReject = (comment: AdminCommentItem) => {
    if (processingId.value) return;
    processingId.value = comment.id;

    router.patch(
        `/admin/komentar/${comment.id}/reject`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.info('Komentar Ditolak', `Komentar dari ${comment.author_name} disembunyikan dari publik.`);
            },
            onError: () => {
                notify.error('Gagal Menolak', 'Terjadi kendala saat menolak komentar.');
            },
            onFinish: () => {
                processingId.value = null;
            },
        }
    );
};

const handleDelete = async (comment: AdminCommentItem) => {
    const ok = await confirmAction({
        title: 'Hapus Komentar?',
        text: `Komentar dari "${comment.author_name}" akan dihapus permanen dari daftar moderasi.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });

    if (!ok) return;

    processingId.value = comment.id;
    router.delete(`/admin/komentar/${comment.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Komentar Dihapus', 'Komentar berhasil dihapus.');
        },
        onError: () => {
            notify.error('Gagal Menghapus', 'Terjadi kendala saat menghapus komentar.');
        },
        onFinish: () => {
            processingId.value = null;
        },
    });
};
</script>

<template>
    <Head title="Moderasi Komentar - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Moderasi Komentar" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Moderasi Komentar Pembaca
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Tinjau, setujui, atau tolak komentar publik sebelum tampil pada halaman detail berita.
                    </p>
                </div>
                <div class="flex items-center gap-2 text-xs">
                    <span class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-amber-50 border border-amber-200 text-amber-800 font-bold">
                        <Clock class="w-3.5 h-3.5" />
                        <span>{{ counts.pending }} Menunggu Moderasi</span>
                    </span>
                </div>
            </div>

            <!-- Filter Tabs & Search -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-4 border-b border-slate-100 flex flex-col md:flex-row md:items-center justify-between gap-3">
                    <div class="flex flex-wrap items-center gap-1.5">
                        <button
                            type="button"
                            :class="[
                                statusFilter === 'all'
                                    ? 'bg-[#024425] text-white'
                                    : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="statusFilter = 'all'"
                        >
                            Semua ({{ counts.all }})
                        </button>
                        <button
                            type="button"
                            :class="[
                                statusFilter === 'pending'
                                    ? 'bg-amber-600 text-white'
                                    : 'bg-amber-50 text-amber-800 hover:bg-amber-100',
                                'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="statusFilter = 'pending'"
                        >
                            Menunggu ({{ counts.pending }})
                        </button>
                        <button
                            type="button"
                            :class="[
                                statusFilter === 'approved'
                                    ? 'bg-[#006c3a] text-white'
                                    : 'bg-emerald-50 text-[#024425] hover:bg-emerald-100',
                                'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="statusFilter = 'approved'"
                        >
                            Disetujui ({{ counts.approved }})
                        </button>
                        <button
                            type="button"
                            :class="[
                                statusFilter === 'rejected'
                                    ? 'bg-rose-700 text-white'
                                    : 'bg-rose-50 text-rose-700 hover:bg-rose-100',
                                'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="statusFilter = 'rejected'"
                        >
                            Ditolak ({{ counts.rejected }})
                        </button>
                    </div>

                    <div class="relative w-full md:w-72">
                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari nama, isi komentar, atau berita..."
                            class="w-full pl-9 pr-3 py-1.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                </div>

                <!-- Empty State -->
                <div v-if="filteredComments.length === 0" class="p-12 text-center space-y-2">
                    <MessageSquare class="w-8 h-8 text-slate-300 mx-auto" />
                    <p class="text-xs font-semibold text-slate-500">
                        Tidak ada komentar pada kategori filter ini.
                    </p>
                </div>

                <!-- Comments List -->
                <ul v-else class="divide-y divide-slate-100">
                    <li
                        v-for="item in filteredComments"
                        :key="item.id"
                        class="p-5 hover:bg-slate-50/70 transition-colors"
                    >
                        <div class="flex flex-col lg:flex-row lg:items-start justify-between gap-4">
                            <!-- Left Content -->
                            <div class="space-y-2 min-w-0 flex-1">
                                <!-- Status & Author Row -->
                                <div class="flex flex-wrap items-center gap-2">
                                    <span
                                        v-if="item.status === 'pending'"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold bg-amber-50 text-amber-800 border border-amber-200"
                                    >
                                        <Clock class="w-3 h-3" />
                                        <span>Menunggu Moderasi</span>
                                    </span>
                                    <span
                                        v-else-if="item.status === 'approved'"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold bg-emerald-50 text-[#024425] border border-emerald-200"
                                    >
                                        <CheckCircle2 class="w-3 h-3 text-[#006c3a]" />
                                        <span>Disetujui</span>
                                    </span>
                                    <span
                                        v-else
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold bg-rose-50 text-rose-700 border border-rose-200"
                                    >
                                        <XCircle class="w-3 h-3" />
                                        <span>Ditolak</span>
                                    </span>

                                    <span
                                        v-if="item.parent_id"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-semibold bg-slate-100 text-slate-600"
                                    >
                                        <CornerDownRight class="w-3 h-3" />
                                        <span>Balasan Komentar</span>
                                    </span>

                                    <span class="text-xs font-extrabold text-slate-900">
                                        {{ item.author_name }}
                                    </span>

                                    <span class="inline-flex items-center gap-1 text-[11px] text-slate-500">
                                        <Mail class="w-3 h-3 text-slate-400" />
                                        {{ item.author_email }}
                                    </span>

                                    <span v-if="item.ip_address" class="inline-flex items-center gap-1 text-[11px] text-slate-400">
                                        <Globe class="w-3 h-3" />
                                        {{ item.ip_address }}
                                    </span>

                                    <span class="text-[11px] text-slate-400">
                                        • {{ formatDateTime(item.created_at) }}
                                    </span>
                                </div>

                                <!-- Comment Body -->
                                <p class="text-xs sm:text-sm text-slate-800 leading-relaxed bg-slate-50/90 border border-slate-200/80 rounded-md px-3.5 py-2.5 whitespace-pre-line">
                                    {{ item.body }}
                                </p>

                                <!-- Target Article Reference -->
                                <div class="flex items-center gap-1.5 text-[11px] text-slate-500">
                                    <span class="font-semibold text-slate-400">Pada berita:</span>
                                    <a
                                        v-if="item.article_slug"
                                        :href="`/berita/${item.article_slug}#komentar`"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1 font-bold text-[#024425] hover:text-[#006c3a] hover:underline truncate max-w-xl"
                                    >
                                        <span class="truncate">{{ item.article_title }}</span>
                                        <ExternalLink class="w-3 h-3 shrink-0" />
                                    </a>
                                    <span v-else class="font-semibold text-slate-600">{{ item.article_title }}</span>
                                </div>
                            </div>

                            <!-- Right Actions -->
                            <div class="flex items-center gap-1.5 shrink-0 self-end lg:self-start">
                                <button
                                    v-if="item.status !== 'approved'"
                                    type="button"
                                    :disabled="processingId === item.id"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm text-xs font-bold text-white bg-[#024425] hover:bg-[#006c3a] disabled:opacity-50 transition-colors cursor-pointer"
                                    @click="handleApprove(item)"
                                >
                                    <Loader2 v-if="processingId === item.id" class="w-3.5 h-3.5 animate-spin" />
                                    <CheckCircle2 v-else class="w-3.5 h-3.5" />
                                    <span>Setujui</span>
                                </button>

                                <button
                                    v-if="item.status !== 'rejected'"
                                    type="button"
                                    :disabled="processingId === item.id"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm text-xs font-semibold text-amber-800 bg-amber-50 hover:bg-amber-100 border border-amber-200 disabled:opacity-50 transition-colors cursor-pointer"
                                    @click="handleReject(item)"
                                >
                                    <XCircle class="w-3.5 h-3.5" />
                                    <span>Tolak</span>
                                </button>

                                <button
                                    type="button"
                                    title="Hapus Komentar"
                                    :disabled="processingId === item.id"
                                    class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 disabled:opacity-50 transition-colors cursor-pointer"
                                    @click="handleDelete(item)"
                                >
                                    <Trash2 class="w-4 h-4" />
                                </button>
                            </div>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>

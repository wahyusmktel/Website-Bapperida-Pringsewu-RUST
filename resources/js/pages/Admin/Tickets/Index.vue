<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    MessageSquare,
    Plus,
    Send,
    Search,
    CheckCircle2,
    Clock,
    AlertCircle,
    X,
    Loader2,
    MapPin,
    ShieldCheck,
    Maximize2,
    Minimize2,
    Move,
    Bold,
    Italic,
    Underline,
    List,
    ListOrdered,
    Quote,
    Heading3,
    RemoveFormatting,
    Paperclip,
    Eye,
    Download,
    FileText,
    Image as ImageIcon,
} from 'lucide-vue-next';

interface TicketMessage {
    id: string;
    sender_user_id: string;
    sender_name: string;
    sender_role: string;
    body: string;
    attachment_path?: string | null;
    attachment_name?: string | null;
    created_at: string;
}

interface TicketItem {
    id: string;
    ticket_code: string;
    subject: string;
    category: string;
    priority: 'normal' | 'high' | 'urgent' | string;
    status: 'open' | 'in_progress' | 'resolved' | 'closed' | string;
    sender_user_id: string;
    sender_name: string;
    sender_role: string;
    sender_district?: string | null;
    sender_village?: string | null;
    target_role: string;
    target_district?: string | null;
    target_village?: string | null;
    created_at: string;
    updated_at: string;
    messages: TicketMessage[];
}

interface CurrentUser {
    id: string;
    name: string;
    role: string;
    district_name?: string | null;
    village_name?: string | null;
}

const props = defineProps<{
    tickets: TicketItem[];
    stats: {
        total: number;
        open: number;
        in_progress: number;
        resolved: number;
    };
    currentUser: CurrentUser;
}>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Dashboard', href: '/admin/dashboard' },
    { label: 'Ticket Komunikasi Antar Role' },
];

const searchQuery = ref('');
const statusFilter = ref('all');
const selectedId = ref<string | null>(props.tickets[0]?.id ?? null);
const showCreateModal = ref(false);
const allDistricts = ref<{ name: string; villages: { name: string }[] }[]>([]);

// ================= INTERACTIVE MODAL (DRAG & MAXIMIZE) =================
const isModalMaximized = ref(false);
const modalOffset = ref({ x: 0, y: 0 });
const isDraggingModal = ref(false);
let dragStartX = 0;
let dragStartY = 0;
let dragOriginX = 0;
let dragOriginY = 0;

const startModalDrag = (event: MouseEvent) => {
    if (isModalMaximized.value) return;
    const target = event.target as HTMLElement | null;
    if (target && target.closest('button')) return;
    isDraggingModal.value = true;
    dragStartX = event.clientX;
    dragStartY = event.clientY;
    dragOriginX = modalOffset.value.x;
    dragOriginY = modalOffset.value.y;
    window.addEventListener('mousemove', onModalDrag);
    window.addEventListener('mouseup', stopModalDrag);
};

const onModalDrag = (event: MouseEvent) => {
    if (!isDraggingModal.value) return;
    modalOffset.value = {
        x: dragOriginX + (event.clientX - dragStartX),
        y: dragOriginY + (event.clientY - dragStartY),
    };
};

const stopModalDrag = () => {
    isDraggingModal.value = false;
    window.removeEventListener('mousemove', onModalDrag);
    window.removeEventListener('mouseup', stopModalDrag);
};

const toggleMaximizeModal = () => {
    isModalMaximized.value = !isModalMaximized.value;
    if (isModalMaximized.value) {
        modalOffset.value = { x: 0, y: 0 };
    }
};

// ================= RICH TEXT EDITOR TOOLBAR =================
const editorRef = ref<HTMLDivElement | null>(null);
const execFormat = (cmd: string, value?: string) => {
    editorRef.value?.focus();
    document.execCommand(cmd, false, value);
    syncEditorValue();
};
const syncEditorValue = () => {
    createForm.message = editorRef.value?.innerHTML || '';
};

// ================= ATTACHMENT PREVIEW MODAL =================
const previewAttachment = ref<{ path: string; name: string } | null>(null);
const isImageFile = (path: string) => /\.(jpg|jpeg|png|webp)$/i.test(path);
const isPdfFile = (path: string) => /\.pdf$/i.test(path);

onMounted(async () => {
    try {
        const res = await fetch('/api/wilayah/pringsewu/pekon');
        if (res.ok) {
            const data = await res.json();
            allDistricts.value = data.districts ?? [];
        }
    } catch {
        // ignore
    }
});

onUnmounted(() => {
    stopModalDrag();
});

const filteredTickets = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.tickets.filter((t) => {
        if (statusFilter.value !== 'all' && t.status !== statusFilter.value) return false;
        if (!q) return true;
        return (
            t.subject.toLowerCase().includes(q) ||
            t.ticket_code.toLowerCase().includes(q) ||
            t.sender_name.toLowerCase().includes(q) ||
            (t.sender_district || '').toLowerCase().includes(q)
        );
    });
});

const activeTicket = computed<TicketItem | null>(() => {
    if (!selectedId.value) return filteredTickets.value[0] ?? null;
    return props.tickets.find((t) => t.id === selectedId.value) ?? filteredTickets.value[0] ?? null;
});

watch(
    () => props.tickets,
    (list) => {
        if (!selectedId.value && list.length > 0) {
            selectedId.value = list[0].id;
        }
    }
);

const createForm = useForm({
    subject: '',
    category: 'Koordinasi Umum',
    priority: 'normal',
    target_role: 'admin_kecamatan',
    target_district: props.currentUser.district_name || 'Pringsewu',
    target_village: '',
    message: '',
    attachment_file: null as File | null,
});

const replyForm = useForm({
    body: '',
    attachment_file: null as File | null,
});

const createFileInputRef = ref<HTMLInputElement | null>(null);
const replyFileInputRef = ref<HTMLInputElement | null>(null);

const openCreateModal = () => {
    isModalMaximized.value = false;
    modalOffset.value = { x: 0, y: 0 };
    createForm.reset('subject', 'message', 'attachment_file');
    showCreateModal.value = true;
    setTimeout(() => {
        if (editorRef.value) editorRef.value.innerHTML = '';
    }, 30);
};

const onCreateFileChange = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0] || null;
    if (file && file.size > 8 * 1024 * 1024) {
        notify.warning('Ukuran Terlalu Besar', 'Maksimal ukuran lampiran adalah 8 MB.');
        (e.target as HTMLInputElement).value = '';
        return;
    }
    createForm.attachment_file = file;
};

const onReplyFileChange = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0] || null;
    if (file && file.size > 8 * 1024 * 1024) {
        notify.warning('Ukuran Terlalu Besar', 'Maksimal ukuran lampiran adalah 8 MB.');
        (e.target as HTMLInputElement).value = '';
        return;
    }
    replyForm.attachment_file = file;
};

const targetVillages = computed(() => {
    const found = allDistricts.value.find((d) => d.name === createForm.target_district);
    return found?.villages ?? [];
});

const roleLabel = (role: string) => {
    switch (role) {
        case 'super_admin':
            return 'Super Admin Kabupaten';
        case 'admin_kecamatan':
            return 'Admin Kecamatan';
        case 'admin_pekon':
            return 'Admin Pekon';
        case 'pengelola_sppg':
            return 'Pengelola SPPG (MBG)';
        default:
            return role;
    }
};

const statusBadge = (status: string) => {
    switch (status) {
        case 'resolved':
            return { label: 'Selesai', cls: 'bg-emerald-50 text-emerald-800 border-emerald-200' };
        case 'closed':
            return { label: 'Ditutup', cls: 'bg-slate-100 text-slate-600 border-slate-200' };
        case 'in_progress':
            return { label: 'Diproses', cls: 'bg-sky-50 text-sky-800 border-sky-200' };
        default:
            return { label: 'Terbuka', cls: 'bg-amber-50 text-amber-800 border-amber-200' };
    }
};

const priorityBadge = (p: string) => {
    if (p === 'urgent') return { label: 'Mendesak', cls: 'bg-rose-600 text-white' };
    if (p === 'high') return { label: 'Tinggi', cls: 'bg-amber-600 text-white' };
    return { label: 'Normal', cls: 'bg-slate-200 text-slate-700' };
};

const submitCreate = () => {
    if (createForm.processing) return;
    syncEditorValue();
    const plainLen = (editorRef.value?.innerText || '').trim().length;
    if (plainLen < 4) {
        notify.warning('Pesan Terlalu Singkat', 'Tuliskan isi pesan atau laporan minimal 4 karakter.');
        return;
    }
    createForm.post('/admin/ticket', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            showCreateModal.value = false;
            createForm.reset('subject', 'message', 'attachment_file');
            if (editorRef.value) editorRef.value.innerHTML = '';
            notify.success('Ticket Terkirim', 'Pesan & lampiran Anda telah masuk ke penerima tujuan.');
        },
        onError: (errs: Record<string, string>) => {
            notify.error('Gagal Membuat Ticket', Object.values(errs)[0] || 'Periksa kembali isian ticket.');
        },
    });
};

const submitReply = () => {
    if (!activeTicket.value || replyForm.processing || !replyForm.body.trim()) return;
    replyForm.post(`/admin/ticket/${activeTicket.value.id}/reply`, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            replyForm.reset();
            if (replyFileInputRef.value) replyFileInputRef.value.value = '';
            notify.success('Balasan Terkirim', 'Pesan balasan berhasil ditambahkan ke percakapan.');
        },
        onError: (errs: Record<string, string>) => {
            notify.error('Gagal Membalas', Object.values(errs)[0] || 'Coba kembali.');
        },
    });
};

const changeStatus = (status: string) => {
    if (!activeTicket.value) return;
    router.post(
        `/admin/ticket/${activeTicket.value.id}/status`,
        { status },
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `Status ticket diubah menjadi ${statusBadge(status).label}.`),
        }
    );
};
</script>

<template>
    <Head title="Ticket Komunikasi Antar Role - BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Ticket Komunikasi" :breadcrumbs="breadcrumbs">
        <div class="space-y-5">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Koordinasi Berjenjang • Pengelola SPPG / Pekon ↔ Kecamatan ↔ Kabupaten
                    </span>
                    <h1 class="text-xl font-extrabold text-slate-900">Ticket Komunikasi Antar Role</h1>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Kanal komunikasi resmi, terdokumentasi ISO, mendukung lampiran file/gambar &amp; terhubung lintas tingkatan wilayah.
                    </p>
                </div>
                <button
                    type="button"
                    class="nav-gloss inline-flex items-center justify-center gap-1.5 px-4 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-xs cursor-pointer shrink-0"
                    @click="openCreateModal"
                >
                    <Plus class="w-4 h-4" />
                    <span>Buat Ticket Baru</span>
                </button>
            </div>

            <!-- KPI Strip -->
            <div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
                <div class="bg-white rounded-xl border border-slate-200 p-3.5">
                    <span class="text-[11px] font-bold text-slate-500">Total Ticket</span>
                    <p class="text-xl font-black text-[#024425] mt-1">{{ stats.total }}</p>
                </div>
                <div class="bg-white rounded-xl border border-amber-200 p-3.5">
                    <span class="text-[11px] font-bold text-amber-700 flex items-center gap-1"><AlertCircle class="w-3.5 h-3.5" /> Terbuka</span>
                    <p class="text-xl font-black text-amber-700 mt-1">{{ stats.open }}</p>
                </div>
                <div class="bg-white rounded-xl border border-sky-200 p-3.5">
                    <span class="text-[11px] font-bold text-sky-700 flex items-center gap-1"><Clock class="w-3.5 h-3.5" /> Diproses</span>
                    <p class="text-xl font-black text-sky-700 mt-1">{{ stats.in_progress }}</p>
                </div>
                <div class="bg-emerald-50/70 rounded-xl border border-emerald-200 p-3.5">
                    <span class="text-[11px] font-bold text-[#024425] flex items-center gap-1"><CheckCircle2 class="w-3.5 h-3.5 text-[#006c3a]" /> Selesai / Ditutup</span>
                    <p class="text-xl font-black text-[#024425] mt-1">{{ stats.resolved }}</p>
                </div>
            </div>

            <!-- Split Panel: Daftar Ticket + Thread Percakapan -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start">
                <!-- List Ticket (Kiri) -->
                <div class="lg:col-span-5 bg-white rounded-xl border border-slate-200 shadow-xs overflow-hidden">
                    <div class="p-3.5 border-b border-slate-100 space-y-2.5">
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Cari kode ticket, subjek, pengirim..."
                                class="w-full pl-8 pr-3 py-2 rounded-lg border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="flex flex-wrap gap-1.5">
                            <button type="button" :class="[statusFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-600', 'px-2.5 py-1 rounded text-[10.5px] font-bold cursor-pointer']" @click="statusFilter = 'all'">Semua</button>
                            <button type="button" :class="[statusFilter === 'open' ? 'bg-amber-600 text-white' : 'bg-slate-100 text-slate-600', 'px-2.5 py-1 rounded text-[10.5px] font-bold cursor-pointer']" @click="statusFilter = 'open'">Terbuka</button>
                            <button type="button" :class="[statusFilter === 'in_progress' ? 'bg-sky-700 text-white' : 'bg-slate-100 text-slate-600', 'px-2.5 py-1 rounded text-[10.5px] font-bold cursor-pointer']" @click="statusFilter = 'in_progress'">Diproses</button>
                            <button type="button" :class="[statusFilter === 'resolved' ? 'bg-emerald-700 text-white' : 'bg-slate-100 text-slate-600', 'px-2.5 py-1 rounded text-[10.5px] font-bold cursor-pointer']" @click="statusFilter = 'resolved'">Selesai</button>
                        </div>
                    </div>

                    <div class="divide-y divide-slate-100 max-h-[540px] overflow-y-auto">
                        <button
                            v-for="t in filteredTickets"
                            :key="t.id"
                            type="button"
                            :class="[
                                activeTicket?.id === t.id ? 'bg-emerald-50/80 border-l-4 border-l-[#024425]' : 'hover:bg-slate-50 border-l-4 border-l-transparent',
                                'w-full text-left p-3.5 transition-colors cursor-pointer space-y-1.5',
                            ]"
                            @click="selectedId = t.id"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <span class="font-mono text-[10px] font-bold text-[#006c3a]">{{ t.ticket_code }}</span>
                                <div class="flex items-center gap-1">
                                    <span :class="[priorityBadge(t.priority).cls, 'px-1.5 py-0.5 rounded text-[9.5px] font-bold']">
                                        {{ priorityBadge(t.priority).label }}
                                    </span>
                                    <span :class="[statusBadge(t.status).cls, 'px-1.5 py-0.5 rounded border text-[9.5px] font-bold']">
                                        {{ statusBadge(t.status).label }}
                                    </span>
                                </div>
                            </div>
                            <h3 class="text-xs font-extrabold text-slate-900 line-clamp-1">{{ t.subject }}</h3>
                            <p class="text-[11px] text-slate-500">
                                Dari: <strong>{{ t.sender_name }}</strong> ({{ roleLabel(t.sender_role) }})
                            </p>
                            <p class="text-[10.5px] text-slate-400">
                                Tujuan: {{ roleLabel(t.target_role) }}
                                <span v-if="t.target_district"> • Kec. {{ t.target_district }}</span>
                                <span v-if="t.target_village"> ({{ t.target_village }})</span>
                            </p>
                        </button>
                        <div v-if="filteredTickets.length === 0" class="p-8 text-center text-xs text-slate-400">
                            Belum ada ticket komunikasi. Klik <strong>Buat Ticket Baru</strong> untuk memulai.
                        </div>
                    </div>
                </div>

                <!-- Thread Percakapan (Kanan) -->
                <div class="lg:col-span-7 bg-white rounded-xl border border-slate-200 shadow-xs overflow-hidden flex flex-col min-h-[540px]">
                    <template v-if="activeTicket">
                        <!-- Header Thread -->
                        <div class="px-5 py-4 bg-slate-50 border-b border-slate-200 flex flex-wrap items-start justify-between gap-3">
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class="font-mono text-[11px] font-extrabold text-[#024425]">{{ activeTicket.ticket_code }}</span>
                                    <span class="px-2 py-0.5 rounded bg-emerald-100 text-[#024425] text-[10px] font-bold">{{ activeTicket.category }}</span>
                                    <span :class="[statusBadge(activeTicket.status).cls, 'px-2 py-0.5 rounded border text-[10px] font-bold']">
                                        {{ statusBadge(activeTicket.status).label }}
                                    </span>
                                </div>
                                <h2 class="text-sm font-extrabold text-slate-900">{{ activeTicket.subject }}</h2>
                                <p class="text-[11px] text-slate-500 flex flex-wrap items-center gap-x-2">
                                    <span><strong>{{ activeTicket.sender_name }}</strong> ({{ roleLabel(activeTicket.sender_role) }})</span>
                                    <span>→</span>
                                    <span class="inline-flex items-center gap-1 font-semibold text-[#024425]">
                                        <ShieldCheck class="w-3 h-3 text-[#006c3a]" />
                                        {{ roleLabel(activeTicket.target_role) }}
                                        <template v-if="activeTicket.target_district">
                                            <MapPin class="w-3 h-3" /> Kec. {{ activeTicket.target_district }}
                                        </template>
                                    </span>
                                </p>
                            </div>

                            <div class="flex items-center gap-1.5">
                                <select
                                    :value="activeTicket.status"
                                    class="px-2.5 py-1.5 rounded-lg border border-slate-300 bg-white text-[11px] font-bold text-slate-700 outline-none focus:border-[#006c3a]"
                                    @change="changeStatus(($event.target as HTMLSelectElement).value)"
                                >
                                    <option value="open">Status: Terbuka</option>
                                    <option value="in_progress">Status: Diproses</option>
                                    <option value="resolved">Status: Selesai</option>
                                    <option value="closed">Status: Ditutup</option>
                                </select>
                            </div>
                        </div>

                        <!-- Messages Feed -->
                        <div class="flex-1 p-5 space-y-3.5 overflow-y-auto max-h-[380px] bg-slate-50/40">
                            <div
                                v-for="m in activeTicket.messages"
                                :key="m.id"
                                :class="[
                                    m.sender_user_id === currentUser.id ? 'ml-auto bg-[#024425] text-white' : 'mr-auto bg-white text-slate-800 border border-slate-200',
                                    'max-w-[88%] rounded-xl px-4 py-3 shadow-2xs space-y-2',
                                ]"
                            >
                                <div class="flex items-center justify-between gap-3 text-[10px]">
                                    <span :class="m.sender_user_id === currentUser.id ? 'text-emerald-200 font-bold' : 'text-[#024425] font-extrabold'">
                                        {{ m.sender_name }} • {{ roleLabel(m.sender_role) }}
                                    </span>
                                    <span :class="m.sender_user_id === currentUser.id ? 'text-emerald-300/80' : 'text-slate-400'" class="font-mono">
                                        {{ m.created_at.slice(0, 16).replace('T', ' ') }}
                                    </span>
                                </div>

                                <!-- Rich HTML Body (sudah disanitasi ketat oleh backend Active WAF) -->
                                <div
                                    class="text-xs leading-relaxed ticket-rich-content"
                                    v-html="m.body"
                                />

                                <!-- Kartu Lampiran (Preview & Unduh) -->
                                <div
                                    v-if="m.attachment_path"
                                    :class="[
                                        m.sender_user_id === currentUser.id
                                            ? 'bg-white/10 border-white/20 text-white'
                                            : 'bg-slate-50 border-slate-200 text-slate-800',
                                        'rounded-lg border p-2.5 flex flex-wrap items-center justify-between gap-2 text-[11px]',
                                    ]"
                                >
                                    <div class="flex items-center gap-2 min-w-0">
                                        <ImageIcon v-if="isImageFile(m.attachment_path)" class="w-4 h-4 shrink-0 text-emerald-400" />
                                        <FileText v-else class="w-4 h-4 shrink-0 text-amber-400" />
                                        <span class="font-bold truncate max-w-[200px]">{{ m.attachment_name || 'Lampiran Berkas' }}</span>
                                    </div>
                                    <div class="flex items-center gap-1.5 shrink-0">
                                        <button
                                            type="button"
                                            class="inline-flex items-center gap-1 px-2.5 py-1 rounded bg-white text-[#024425] hover:bg-emerald-50 text-[10.5px] font-bold cursor-pointer"
                                            @click="previewAttachment = { path: m.attachment_path!, name: m.attachment_name || 'Lampiran' }"
                                        >
                                            <Eye class="w-3 h-3" />
                                            <span>Preview</span>
                                        </button>
                                        <a
                                            :href="m.attachment_path"
                                            :download="m.attachment_name || 'lampiran'"
                                            class="inline-flex items-center gap-1 px-2.5 py-1 rounded bg-[#006c3a] hover:bg-[#024425] text-white text-[10.5px] font-bold"
                                        >
                                            <Download class="w-3 h-3" />
                                            <span>Unduh</span>
                                        </a>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <!-- Reply Box + Optional Attachment -->
                        <form
                            v-if="activeTicket.status !== 'closed'"
                            @submit.prevent="submitReply"
                            class="p-3.5 bg-white border-t border-slate-200 space-y-2"
                        >
                            <div class="flex items-end gap-2">
                                <textarea
                                    v-model="replyForm.body"
                                    rows="2"
                                    required
                                    placeholder="Tulis balasan koordinasi Anda di sini..."
                                    class="flex-1 px-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a] resize-none"
                                />
                                <button
                                    type="submit"
                                    :disabled="replyForm.processing"
                                    class="inline-flex items-center gap-1.5 px-4 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer shrink-0"
                                >
                                    <Loader2 v-if="replyForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                    <Send v-else class="w-3.5 h-3.5" />
                                    <span>Kirim</span>
                                </button>
                            </div>
                            <div class="flex items-center justify-between gap-2 text-[11px]">
                                <input
                                    ref="replyFileInputRef"
                                    type="file"
                                    accept=".jpg,.jpeg,.png,.webp,.pdf,.docx,.xlsx"
                                    class="hidden"
                                    @change="onReplyFileChange"
                                />
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded border border-slate-200 bg-slate-50 hover:bg-emerald-50 text-slate-700 font-semibold cursor-pointer"
                                    @click="replyFileInputRef?.click()"
                                >
                                    <Paperclip class="w-3.5 h-3.5 text-[#006c3a]" />
                                    <span>{{ replyForm.attachment_file ? replyForm.attachment_file.name : 'Lampirkan File / Gambar (Maks 8 MB)' }}</span>
                                </button>
                                <button
                                    v-if="replyForm.attachment_file"
                                    type="button"
                                    class="text-rose-600 hover:underline font-bold cursor-pointer"
                                    @click="replyForm.attachment_file = null"
                                >
                                    Hapus Lampiran
                                </button>
                            </div>
                        </form>
                        <div v-else class="p-3 bg-slate-100 text-center text-xs font-semibold text-slate-500">
                            Ticket ini telah ditutup. Ubah status di kanan atas jika ingin membuka kembali diskusi.
                        </div>
                    </template>

                    <div v-else class="flex-1 flex flex-col items-center justify-center p-10 text-center text-slate-400 space-y-2">
                        <MessageSquare class="w-10 h-10 text-slate-300" />
                        <p class="text-sm font-bold text-slate-600">Pilih ticket di sebelah kiri atau buat ticket baru</p>
                        <p class="text-xs">Semua komunikasi antar Pengelola SPPG, Admin Pekon, Admin Kecamatan, &amp; Super Admin tersimpan aman di sini.</p>
                    </div>
                </div>
            </div>
        </div>

        <!-- MODAL BUAT TICKET BARU (BESAR, DRAGGABLE, MAXIMIZE, TAPIS, RICH TEXT TOOLBAR & LAMPIRAN) -->
        <Teleport to="body">
            <div v-if="showCreateModal" class="fixed inset-0 z-[110] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-2 sm:p-4">
                <form
                    @submit.prevent="submitCreate"
                    :style="
                        isModalMaximized
                            ? undefined
                            : { transform: `translate(${modalOffset.x}px, ${modalOffset.y}px)` }
                    "
                    :class="[
                        isModalMaximized
                            ? 'w-[98vw] max-w-none h-[96vh] max-h-[96vh] rounded-lg'
                            : 'w-full max-w-4xl max-h-[93vh] rounded-xl',
                        'bg-white border border-slate-200 shadow-2xl flex flex-col overflow-hidden transition-[width,height] duration-150',
                    ]"
                >
                    <!-- Header Tapis + Drag + Maximize -->
                    <div
                        class="relative px-5 py-4 bg-[#024425] text-white flex items-center justify-between gap-4 shrink-0 overflow-hidden select-none"
                        :class="isModalMaximized ? 'cursor-default' : 'cursor-grab active:cursor-grabbing'"
                        @mousedown="startModalDrag"
                    >
                        <img src="/images/backgrounds/modal_header_tapis_gajah.jpg" alt="" aria-hidden="true" class="absolute inset-0 w-full h-full object-cover opacity-30 pointer-events-none" />
                        <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/92 via-[#024425]/80 to-[#006c3a]/70 pointer-events-none" />

                        <div class="relative z-10 min-w-0">
                            <div class="flex items-center gap-2">
                                <Move v-if="!isModalMaximized" class="w-3.5 h-3.5 text-emerald-300/80 shrink-0" />
                                <h3 class="text-sm sm:text-base font-extrabold truncate">Buat Ticket Komunikasi Baru</h3>
                            </div>
                            <p class="text-[11px] text-emerald-100 mt-0.5">
                                Kirim laporan, koordinasi, &amp; berkas lampiran antar role wilayah Kabupaten Pringsewu
                                <span v-if="!isModalMaximized" class="hidden sm:inline text-emerald-200/80"> • Seret header untuk memindahkan modal</span>
                            </p>
                        </div>

                        <div class="relative z-10 flex items-center gap-1.5 shrink-0">
                            <button
                                type="button"
                                :title="isModalMaximized ? 'Kembalikan ukuran semula' : 'Perbesar modal (Maximize)'"
                                class="p-1.5 rounded-lg bg-black/25 hover:bg-black/45 text-white cursor-pointer"
                                @click="toggleMaximizeModal"
                            >
                                <Minimize2 v-if="isModalMaximized" class="w-4 h-4" />
                                <Maximize2 v-else class="w-4 h-4" />
                            </button>
                            <button
                                type="button"
                                title="Tutup modal"
                                class="p-1.5 rounded-lg bg-black/25 hover:bg-rose-600 text-white cursor-pointer"
                                @click="showCreateModal = false"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <!-- Scrollable Form Body -->
                    <div class="p-5 sm:p-6 overflow-y-auto space-y-4 text-xs flex-1">
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div class="sm:col-span-2">
                                <label class="block font-bold text-slate-700 mb-1">Subjek / Judul Ticket *</label>
                                <input v-model="createForm.subject" type="text" required placeholder="Contoh: Kendala verifikasi SPPG / Permohonan Koordinasi Musrenbang" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 font-semibold outline-none focus:border-[#006c3a]" />
                            </div>

                            <div>
                                <label class="block font-bold text-slate-700 mb-1">Kategori</label>
                                <select v-model="createForm.category" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white">
                                    <option value="SPPG MBG">SPPG MBG</option>
                                    <option value="E-Musrenbang">E-Musrenbang</option>
                                    <option value="Akun & Akses">Akun &amp; Akses</option>
                                    <option value="Teknis Sistem">Teknis Sistem</option>
                                    <option value="Koordinasi Umum">Koordinasi Umum</option>
                                </select>
                            </div>
                            <div>
                                <label class="block font-bold text-slate-700 mb-1">Prioritas</label>
                                <select v-model="createForm.priority" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white">
                                    <option value="normal">Normal</option>
                                    <option value="high">Tinggi</option>
                                    <option value="urgent">Mendesak</option>
                                </select>
                            </div>

                            <div class="sm:col-span-2">
                                <label class="block font-bold text-slate-700 mb-1">Tujuan Role Penerima *</label>
                                <select v-model="createForm.target_role" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white font-semibold">
                                    <option value="super_admin">Super Admin Kabupaten (BAPPERIDA)</option>
                                    <option value="admin_kecamatan">Admin Kecamatan</option>
                                    <option value="admin_pekon">Admin Pekon / Kelurahan</option>
                                    <option value="pengelola_sppg">Pengelola Dapur SPPG (MBG)</option>
                                </select>
                            </div>

                            <template v-if="createForm.target_role !== 'super_admin'">
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">Kecamatan Tujuan</label>
                                    <select v-model="createForm.target_district" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white">
                                        <option v-for="d in allDistricts" :key="d.name" :value="d.name">Kec. {{ d.name }}</option>
                                    </select>
                                </div>
                                <div v-if="createForm.target_role === 'admin_pekon' || createForm.target_role === 'pengelola_sppg'">
                                    <label class="block font-bold text-slate-700 mb-1">Pekon Tujuan (Opsional)</label>
                                    <select v-model="createForm.target_village" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white">
                                        <option value="">Semua Pekon di Kec. ini</option>
                                        <option v-for="v in targetVillages" :key="v.name" :value="v.name">{{ v.name }}</option>
                                    </select>
                                </div>
                            </template>
                        </div>

                        <!-- Rich Text Editor dengan Formatting Toolbar -->
                        <div class="space-y-1">
                            <label class="block font-bold text-slate-700">Isi Pesan / Laporan *</label>
                            <div class="rounded-lg border border-slate-300 overflow-hidden focus-within:border-[#006c3a]">
                                <div class="px-2.5 py-2 bg-slate-50 border-b border-slate-200 flex flex-wrap items-center gap-1">
                                    <button type="button" title="Tebal (Bold)" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('bold')"><Bold class="w-3.5 h-3.5" /></button>
                                    <button type="button" title="Miring (Italic)" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('italic')"><Italic class="w-3.5 h-3.5" /></button>
                                    <button type="button" title="Garis Bawah (Underline)" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('underline')"><Underline class="w-3.5 h-3.5" /></button>
                                    <span class="w-px h-4 bg-slate-300 mx-1" />
                                    <button type="button" title="Subjudul" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('formatBlock', 'H3')"><Heading3 class="w-3.5 h-3.5" /></button>
                                    <button type="button" title="Daftar Poin" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('insertUnorderedList')"><List class="w-3.5 h-3.5" /></button>
                                    <button type="button" title="Daftar Nomor" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('insertOrderedList')"><ListOrdered class="w-3.5 h-3.5" /></button>
                                    <button type="button" title="Kutipan" class="p-1.5 rounded hover:bg-emerald-100 text-slate-700 cursor-pointer" @click="execFormat('formatBlock', 'BLOCKQUOTE')"><Quote class="w-3.5 h-3.5" /></button>
                                    <span class="w-px h-4 bg-slate-300 mx-1" />
                                    <button type="button" title="Bersihkan Format" class="p-1.5 rounded hover:bg-rose-100 text-slate-700 cursor-pointer" @click="execFormat('removeFormat')"><RemoveFormatting class="w-3.5 h-3.5" /></button>
                                </div>
                                <div
                                    ref="editorRef"
                                    contenteditable="true"
                                    class="min-h-[160px] p-3.5 text-xs text-slate-800 outline-none ticket-rich-content bg-white"
                                    data-placeholder="Tuliskan rincian laporan, koordinasi, atau kendala Anda di sini..."
                                    @input="syncEditorValue"
                                />
                            </div>
                        </div>

                        <!-- Field Lampiran File & Gambar -->
                        <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200 space-y-2">
                            <div class="flex items-center justify-between gap-2">
                                <label class="font-bold text-slate-700 flex items-center gap-1.5">
                                    <Paperclip class="w-3.5 h-3.5 text-[#006c3a]" />
                                    <span>Lampiran File / Gambar (Opsional — JPG, PNG, WebP, PDF, DOCX, XLSX • Maks 8 MB)</span>
                                </label>
                                <button
                                    v-if="createForm.attachment_file"
                                    type="button"
                                    class="text-[11px] font-bold text-rose-600 hover:underline cursor-pointer"
                                    @click="createForm.attachment_file = null"
                                >
                                    Hapus
                                </button>
                            </div>
                            <input
                                ref="createFileInputRef"
                                type="file"
                                accept=".jpg,.jpeg,.png,.webp,.pdf,.docx,.xlsx"
                                class="block w-full text-xs text-slate-600 file:mr-3 file:py-2 file:px-3.5 file:rounded-lg file:border-0 file:text-xs file:font-bold file:bg-[#024425] file:text-white hover:file:bg-[#006c3a] file:cursor-pointer"
                                @change="onCreateFileChange"
                            />
                        </div>
                    </div>

                    <!-- Footer Modal -->
                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end gap-2 shrink-0">
                        <button type="button" class="px-4 py-2 rounded-lg border border-slate-300 bg-white text-xs font-bold text-slate-700 cursor-pointer" @click="showCreateModal = false">Batal</button>
                        <button type="submit" :disabled="createForm.processing" class="inline-flex items-center gap-1.5 px-5 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="createForm.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Send v-else class="w-3.5 h-3.5" />
                            <span>{{ createForm.processing ? 'Mengirim...' : 'Kirim Ticket' }}</span>
                        </button>
                    </div>
                </form>
            </div>
        </Teleport>

        <!-- MODAL DETAIL & PREVIEW LAMPIRAN (GAMBAR & PDF) -->
        <Teleport to="body">
            <div v-if="previewAttachment" class="fixed inset-0 z-[125] bg-slate-950/85 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6">
                <div class="bg-white rounded-xl border border-slate-200 shadow-2xl w-full max-w-4xl max-h-[92vh] flex flex-col overflow-hidden">
                    <div class="relative px-5 py-3.5 bg-[#024425] text-white flex items-center justify-between gap-3 overflow-hidden shrink-0">
                        <img src="/images/backgrounds/modal_header_tapis_gajah.jpg" alt="" class="absolute inset-0 w-full h-full object-cover opacity-25 pointer-events-none" />
                        <div class="relative z-10 min-w-0">
                            <h3 class="text-sm font-extrabold truncate">Detail Lampiran Ticket</h3>
                            <p class="text-[11px] text-emerald-200 truncate">{{ previewAttachment.name }}</p>
                        </div>
                        <div class="relative z-10 flex items-center gap-2 shrink-0">
                            <a
                                :href="previewAttachment.path"
                                :download="previewAttachment.name"
                                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-white text-[#024425] hover:bg-emerald-50 text-xs font-bold"
                            >
                                <Download class="w-3.5 h-3.5" />
                                <span>Unduh Berkas</span>
                            </a>
                            <button
                                type="button"
                                class="p-1.5 rounded-lg bg-black/30 hover:bg-rose-600 text-white cursor-pointer"
                                @click="previewAttachment = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="flex-1 bg-slate-100 p-4 overflow-auto flex items-center justify-center min-h-[420px]">
                        <img
                            v-if="isImageFile(previewAttachment.path)"
                            :src="previewAttachment.path"
                            :alt="previewAttachment.name"
                            class="max-h-[75vh] w-auto object-contain rounded-lg shadow-md bg-white"
                        />
                        <iframe
                            v-else-if="isPdfFile(previewAttachment.path)"
                            :src="previewAttachment.path"
                            class="w-full h-[75vh] rounded-lg border border-slate-300 bg-white"
                            title="Preview Dokumen PDF"
                        />
                        <div v-else class="text-center space-y-3 p-8 bg-white rounded-xl border border-slate-200 max-w-md">
                            <FileText class="w-12 h-12 text-[#006c3a] mx-auto" />
                            <h4 class="text-sm font-extrabold text-slate-900">{{ previewAttachment.name }}</h4>
                            <p class="text-xs text-slate-500">
                                Format berkas dokumen kantor (DOCX/XLSX) dapat langsung diunduh untuk dibuka di komputer Anda.
                            </p>
                            <a
                                :href="previewAttachment.path"
                                :download="previewAttachment.name"
                                class="inline-flex items-center gap-2 px-5 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold"
                            >
                                <Download class="w-4 h-4" />
                                <span>Unduh Sekarang</span>
                            </a>
                        </div>
                    </div>
                </div>
            </div>
        </Teleport>
    </AdminLayout>
</template>

<style scoped>
.ticket-rich-content :deep(ul) {
    list-style-type: disc;
    padding-left: 1.25rem;
    margin: 0.25rem 0;
}
.ticket-rich-content :deep(ol) {
    list-style-type: decimal;
    padding-left: 1.25rem;
    margin: 0.25rem 0;
}
.ticket-rich-content :deep(h3) {
    font-size: 0.9rem;
    font-weight: 800;
    margin: 0.25rem 0;
}
.ticket-rich-content :deep(blockquote) {
    border-left: 3px solid #10b981;
    padding-left: 0.75rem;
    font-style: italic;
    margin: 0.35rem 0;
    opacity: 0.9;
}
</style>

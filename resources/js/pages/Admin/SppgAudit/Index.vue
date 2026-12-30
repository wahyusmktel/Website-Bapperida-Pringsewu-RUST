<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import SppgGuideModal from '@/components/SppgGuideModal.vue';
import SppgEvidenceUpload from '@/components/SppgEvidenceUpload.vue';
import { SPPG_GUIDELINES, type SppgIndicatorGuide } from '@/data/sppgGuidelines';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    ClipboardCheck,
    Plus,
    Eye,
    Pencil,
    Lock,
    Trash2,
    CheckCircle2,
    AlertTriangle,
    FileText,
    MapPin,
    BookOpen,
    Save,
    Loader2,
    X,
    Search,
    ShieldCheck,
    Building2,
    Maximize2,
    Minimize2,
    Move,
    Info,
    RefreshCw,
} from 'lucide-vue-next';

interface SppgIndicators {
    has_slhs: boolean;
    slhs_expiry_date: string;
    has_halal: boolean;
    halal_expiry_date: string;
    head_present: boolean;
    head_name: string;
    head_phone: string;
    nutritionist_status: string;
    nutritionist_name: string;
    finance_present: boolean;
    finance_name: string;
    chef_present: boolean;
    chef_name: string;
    chef_has_experience: boolean;
    chef_paklaring_number: string;
    drinking_water_source: string;
    cooking_water_source: string;
    chiller_unit_count: number;
    chiller_temp_celsius: number | null;
    chiller_status: string;
    freezer_unit_count: number;
    freezer_temp_celsius: number | null;
    freezer_status: string;
    stove_high_pressure_count: number;
    stove_low_pressure_count: number;
    stove_all_working: boolean;
    sink_persiapan: boolean;
    sink_pemorsian: boolean;
    sink_pengolahan: boolean;
    sink_kamar_mandi: boolean;
    sink_jalan_masuk: boolean;
    ipal_functioning: boolean;
    grease_trap_functioning: boolean;
    apar_available: boolean;
    apar_is_valid: boolean;
    apar_expiry_date: string;
    label_has_time_limit: boolean;
    label_has_no_takeaway: boolean;
    land_area_sqm: number;
    building_area_sqm: number;
    area_compliance: string;
    rack_dry_material: string;
    pallet_dry_material: string;
    rack_wet_material: string;
    pallet_wet_material: string;
    production_flow_status: string;
    production_flow_video_url: string;
    cctv_all_critical_points: boolean;
    cctv_unit_count: number;
    internet_speed_test_available: boolean;
    internet_download_mbps: number;
    evidence_photos: Record<string, string>;
}

interface SppgAuditItem {
    id: string;
    inspection_number: string | null;
    inspection_date: string;
    sppg_id_code: string;
    sppg_name: string;
    sppg_type: string;
    district_name: string;
    village_name: string | null;
    address: string | null;
    latitude: number | null;
    longitude: number | null;
    inspector_name: string;
    beneficiary_count: number;
    assessment_mode: string;
    indicators: SppgIndicators;
    score_legalitas_sdm: number;
    score_keamanan_pangan: number;
    score_lahan_keselamatan: number;
    total_score: number;
    grade: string;
    recommendation: string;
    recommendation_reason: string | null;
    workflow_status: string;
    kecamatan_verifier_name: string | null;
    kecamatan_verified_at: string | null;
    kecamatan_notes: string | null;
    kabupaten_verifier_name: string | null;
    kabupaten_verified_at: string | null;
    kabupaten_notes: string | null;
    satgas_leader_name: string | null;
    audit_version?: number;
    is_latest?: boolean;
}

interface Props {
    audits: SppgAuditItem[];
    stats: {
        total: number;
        waiting_kecamatan: number;
        waiting_kabupaten: number;
        revision: number;
        published: number;
        grade_a: number;
    };
    userRole: 'super_admin' | 'admin_kecamatan' | 'pengelola_sppg' | string;
    userDistrict: string | null;
    userVillage: string | null;
    userName: string;
    allowKecamatanEdit: boolean;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Layanan & Audit' },
    { label: 'Audit SPPG (MBG)' },
];

const districts = [
    'Pringsewu',
    'Gadingrejo',
    'Ambarawa',
    'Pardasuka',
    'Pagelaran',
    'Pagelaran Utara',
    'Banyumas',
    'Sukoharjo',
    'Adiluwih',
];

const defaultIndicators = (): SppgIndicators => ({
    has_slhs: true,
    slhs_expiry_date: '',
    has_halal: true,
    halal_expiry_date: '',
    head_present: true,
    head_name: '',
    head_phone: '',
    nutritionist_status: 'ada_gizi',
    nutritionist_name: '',
    finance_present: true,
    finance_name: '',
    chef_present: true,
    chef_name: '',
    chef_has_experience: true,
    chef_paklaring_number: '',
    drinking_water_source: 'ro',
    cooking_water_source: 'galon',
    chiller_unit_count: 1,
    chiller_temp_celsius: 4.0,
    chiller_status: 'optimal_le_5',
    freezer_unit_count: 1,
    freezer_temp_celsius: -18.5,
    freezer_status: 'optimal_le_minus18',
    stove_high_pressure_count: 2,
    stove_low_pressure_count: 2,
    stove_all_working: true,
    sink_persiapan: true,
    sink_pemorsian: true,
    sink_pengolahan: true,
    sink_kamar_mandi: true,
    sink_jalan_masuk: true,
    ipal_functioning: true,
    grease_trap_functioning: true,
    apar_available: true,
    apar_is_valid: true,
    apar_expiry_date: '',
    label_has_time_limit: true,
    label_has_no_takeaway: true,
    land_area_sqm: 350,
    building_area_sqm: 200,
    area_compliance: 'sesuai',
    rack_dry_material: 'stainless',
    pallet_dry_material: 'stainless',
    rack_wet_material: 'stainless',
    pallet_wet_material: 'stainless',
    production_flow_status: 'sesuai_tanpa_catatan',
    production_flow_video_url: '',
    cctv_all_critical_points: true,
    cctv_unit_count: 10,
    internet_speed_test_available: true,
    internet_download_mbps: 50,
    evidence_photos: {},
});

const searchQuery = ref('');
const statusFilter = ref('all');
const districtFilter = ref('all');
const showFormModal = ref(false);
const editingId = ref<string | null>(null);
const activeDetailItem = ref<SppgAuditItem | null>(null);
const isEditUnlocked = ref(true);
const activeGuide = ref<SppgIndicatorGuide | null>(null);
const verifyTarget = ref<SppgAuditItem | null>(null);
const verifyStage = ref<'kecamatan' | 'kabupaten'>('kecamatan');
const showMapPicker = ref(false);

const ind = ref<SppgIndicators>(defaultIndicators());

const form = useForm({
    sppg_name: '',
    sppg_id_code: '',
    sppg_type: 'Mandiri',
    district_name: props.userDistrict || 'Pringsewu',
    village_name: props.userVillage || '',
    address: '',
    latitude: -5.3585 as number | null,
    longitude: 104.9744 as number | null,
    inspection_date: new Date().toISOString().slice(0, 10),
    inspector_name: props.userName || '',
    beneficiary_count: 1500,
    recommendation_reason: '',
    indicators_json: '',
    publish_immediately: false,
});

const verifyForm = useForm({
    decision: 'approve',
    notes: '',
    satgas_leader_name: 'Ketua Satgas Percepatan MBG Kab. Pringsewu',
});

// Live Client-Side Preview Score (sama persis dengan rumus resmi BGN di backend Rust)
const liveScore = computed(() => {
    const x = ind.value;
    const s1 = (x.has_slhs ? 6 : 0) + (x.has_halal ? 6 : 0);
    const s2 =
        (x.head_present ? 2 : 0) +
        (x.nutritionist_status === 'ada_gizi' ? 2 : x.nutritionist_status === 'ada_tekpang' ? 1 : 0) +
        (x.finance_present ? 1 : 0);
    const s3 = (x.chef_present ? 3 : 0) + (x.chef_has_experience ? 3 : 0);
    const s4 = x.drinking_water_source === 'ro' ? 7 : x.drinking_water_source === 'galon' ? 6 : x.drinking_water_source === 'pdam' ? 4 : 0;
    const s5 = x.cooking_water_source === 'ro' ? 9 : x.cooking_water_source === 'galon' ? 8 : x.cooking_water_source === 'pdam' ? 6 : 2;
    const s6 =
        (x.chiller_status === 'optimal_le_5' ? 5 : x.chiller_status === 'above_5' ? 3 : 0) +
        (x.freezer_status === 'optimal_le_minus18' ? 6 : x.freezer_status === 'above_minus18' ? 3 : 0);
    const ratio = ((Math.max(0, x.stove_high_pressure_count) + Math.max(0, x.stove_low_pressure_count)) * 450) / Math.max(1, form.beneficiary_count || 1);
    const hasHp = x.stove_high_pressure_count > 0;
    const s7 = ratio >= 1 ? (x.stove_all_working && hasHp ? 4 : !x.stove_all_working && hasHp ? 2 : x.stove_all_working ? 1 : 0) : 0;
    const sinks = [x.sink_persiapan, x.sink_pemorsian, x.sink_pengolahan, x.sink_kamar_mandi, x.sink_jalan_masuk].filter(Boolean).length;
    const s8 = Math.round(sinks * 1.2 * 100) / 100 + (x.ipal_functioning ? 4 : 0) + (x.grease_trap_functioning ? 2 : 0);
    const s9 = x.apar_available && x.apar_is_valid ? 5 : 0;
    const s10 = (x.label_has_time_limit ? 1.5 : 0) + (x.label_has_no_takeaway ? 1.5 : 0);
    const s11 = x.area_compliance === 'sesuai' ? 7 : x.area_compliance === 'di_bawah_standar' ? 3 : 0;
    const mat = (m: string) => (m === 'stainless' ? 2 : m === 'besi_plastik' ? 1.75 : 0);
    const s12 = mat(x.rack_dry_material) + mat(x.pallet_dry_material) + mat(x.rack_wet_material) + mat(x.pallet_wet_material);
    const s13 = x.production_flow_status === 'sesuai_tanpa_catatan' ? 8 : x.production_flow_status === 'sesuai_dengan_catatan' ? 6 : x.production_flow_status === 'tidak_sesuai' ? 4 : 0;
    const s14 = (x.cctv_all_critical_points ? 1.5 : 0) + (x.internet_speed_test_available ? 1.5 : 0);
    const total = Math.min(100, Math.round((s1 + s2 + s3 + s4 + s5 + s6 + s7 + s8 + s9 + s10 + s11 + s12 + s13 + s14) * 100) / 100);
    const grade = total >= 85 ? 'Grade A' : total >= 70 ? 'Grade B' : 'Grade D';
    return { total, grade, ratio: Math.round(ratio * 100) / 100 };
});

const filteredAudits = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.audits.filter((a) => {
        const mQ =
            !q ||
            a.sppg_name.toLowerCase().includes(q) ||
            a.sppg_id_code.toLowerCase().includes(q) ||
            a.district_name.toLowerCase().includes(q);
        const mS = statusFilter.value === 'all' || a.workflow_status === statusFilter.value;
        const mD = districtFilter.value === 'all' || a.district_name === districtFilter.value;
        return mQ && mS && mD;
    });
});

const workflowBadge = (status: string) => {
    switch (status) {
        case 'published':
            return { label: 'Terbit Publik (Sah)', cls: 'bg-emerald-50 text-[#024425] border-emerald-300' };
        case 'kecamatan_verified':
            return { label: 'Lolos Kecamatan → Tunggu Kab.', cls: 'bg-sky-50 text-sky-800 border-sky-200' };
        case 'kecamatan_revision':
            return { label: 'Revisi Kecamatan', cls: 'bg-rose-50 text-rose-700 border-rose-200' };
        case 'kabupaten_revision':
            return { label: 'Revisi Kabupaten', cls: 'bg-rose-50 text-rose-700 border-rose-200' };
        default:
            return { label: 'Self-Asesmen → Tunggu Kec.', cls: 'bg-amber-50 text-amber-800 border-amber-200' };
    }
};

const gradeBadge = (grade: string) => {
    if (grade === 'Grade A') return 'bg-[#024425] text-white';
    if (grade === 'Grade B') return 'bg-amber-600 text-white';
    return 'bg-rose-600 text-white';
};

const openGuide = (num: number) => {
    activeGuide.value = SPPG_GUIDELINES[num] || null;
};

const openCreate = () => {
    editingId.value = null;
    activeDetailItem.value = null;
    isEditUnlocked.value = true;
    form.reset();
    form.district_name = props.userDistrict || 'Pringsewu';
    form.village_name = props.userVillage || '';
    form.inspector_name = props.userName || '';
    form.inspection_date = new Date().toISOString().slice(0, 10);
    form.latitude = -5.3585;
    form.longitude = 104.9744;
    form.beneficiary_count = 1500;
    form.publish_immediately = false;
    ind.value = defaultIndicators();
    isModalMaximized.value = false;
    modalOffset.value = { x: 0, y: 0 };
    showMapPicker.value = false;
    showFormModal.value = true;
    void fetchVillagesForDistrict(form.district_name);
};

const openEdit = (item: SppgAuditItem) => {
    editingId.value = item.id;
    activeDetailItem.value = item;
    // Keamanan integritas: data Self-Asesmen SPPG bersifat Read-Only saat dibuka Super Admin / Admin Kecamatan hingga dikonfirmasi klik "Edit Data"
    const isReviewerViewingSelfAssessment =
        (props.userRole === 'super_admin' || props.userRole === 'admin_kecamatan') &&
        item.assessment_mode === 'self_assessment';
    isEditUnlocked.value = !isReviewerViewingSelfAssessment;
    form.sppg_name = item.sppg_name;
    form.sppg_id_code = item.sppg_id_code;
    form.sppg_type = item.sppg_type;
    form.district_name = item.district_name;
    form.village_name = item.village_name || '';
    form.address = item.address || '';
    form.latitude = item.latitude ?? -5.3585;
    form.longitude = item.longitude ?? 104.9744;
    form.inspection_date = item.inspection_date;
    form.inspector_name = item.inspector_name;
    form.beneficiary_count = item.beneficiary_count;
    form.recommendation_reason = item.recommendation_reason || '';
    form.publish_immediately = false;
    ind.value = {
        ...defaultIndicators(),
        ...item.indicators,
        evidence_photos: { ...(item.indicators?.evidence_photos || {}) },
    };
    isModalMaximized.value = false;
    modalOffset.value = { x: 0, y: 0 };
    showMapPicker.value = false;
    showFormModal.value = true;
    void fetchVillagesForDistrict(form.district_name);
};

const EVIDENCE_CODES = ['01', '02', '03', '04', '05', '06', '07', '08', '09', '10', '11', '12', '13', '14'] as const;
const uploadedEvidenceCount = computed(() =>
    EVIDENCE_CODES.filter((c) => Boolean(ind.value.evidence_photos?.[c])).length
);

const openNewVersion = (item: SppgAuditItem) => {
    editingId.value = null;
    activeDetailItem.value = null;
    isEditUnlocked.value = true;
    form.reset();
    form.sppg_name = item.sppg_name;
    form.sppg_id_code = item.sppg_id_code;
    form.sppg_type = item.sppg_type;
    form.district_name = item.district_name;
    form.village_name = item.village_name || '';
    form.address = item.address || '';
    form.latitude = item.latitude ?? -5.3585;
    form.longitude = item.longitude ?? 104.9744;
    form.inspection_date = new Date().toISOString().slice(0, 10);
    form.inspector_name = props.userName || '';
    form.beneficiary_count = item.beneficiary_count;
    form.recommendation_reason = '';
    form.publish_immediately = false;
    ind.value = {
        ...defaultIndicators(),
        ...item.indicators,
        evidence_photos: {},
    };
    isModalMaximized.value = false;
    modalOffset.value = { x: 0, y: 0 };
    showMapPicker.value = false;
    showFormModal.value = true;
    void fetchVillagesForDistrict(form.district_name);
    notify.info(
        `Audit Versi Baru (v${(item.audit_version || 1) + 1})`,
        `Identitas "${item.sppg_name}" telah terisi otomatis. Unggah foto dokumentasi terbaru untuk periode audit ini.`
    );
};

const isPengelolaCreateDisabled = computed(() => {
    if (props.userRole !== 'pengelola_sppg') return false;
    const hasLocked = props.audits.some((a) =>
        ['self_assessment_submitted', 'kecamatan_verified', 'published'].includes(a.workflow_status)
    );
    const hasRevision = props.audits.some((a) =>
        ['kecamatan_revision', 'kabupaten_revision'].includes(a.workflow_status)
    );
    return hasLocked && !hasRevision;
});

const togglingKecamatanEdit = ref(false);
const toggleKecamatanEditPolicy = () => {
    if (props.userRole !== 'super_admin' || togglingKecamatanEdit.value) return;
    togglingKecamatanEdit.value = true;
    router.post(
        '/admin/audit-sppg/settings',
        { allow_kecamatan_edit: !props.allowKecamatanEdit },
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.success(
                    'Kebijakan Diperbarui',
                    !props.allowKecamatanEdit
                        ? 'Admin Kecamatan kini DIIZINKAN mengedit data Self-Asesmen SPPG.'
                        : 'Admin Kecamatan kini hanya dapat melihat (Read-Only) data Self-Asesmen SPPG.'
                );
            },
            onFinish: () => {
                togglingKecamatanEdit.value = false;
            },
        }
    );
};

const isPengelolaReadOnly = computed(() => {
    if (!activeDetailItem.value || props.userRole !== 'pengelola_sppg') return false;
    return !['kecamatan_revision', 'kabupaten_revision'].includes(activeDetailItem.value.workflow_status);
});

const isSelfAssessmentReadOnly = computed(() => {
    if (!activeDetailItem.value) return false;
    return (
        (props.userRole === 'super_admin' || props.userRole === 'admin_kecamatan') &&
        activeDetailItem.value.assessment_mode === 'self_assessment' &&
        !isEditUnlocked.value
    );
});

const canShowUnlockEditButton = computed(() => {
    if (!isSelfAssessmentReadOnly.value) return false;
    if (props.userRole === 'super_admin') return true;
    if (props.userRole === 'admin_kecamatan') return props.allowKecamatanEdit;
    return false;
});

const canEditCurrentModal = computed(() => {
    if (!activeDetailItem.value) return true;
    if (isPengelolaReadOnly.value) return false;
    if (isSelfAssessmentReadOnly.value) return false;
    if (props.userRole === 'super_admin' || props.userRole === 'admin_kecamatan') return true;
    return ['kecamatan_revision', 'kabupaten_revision'].includes(activeDetailItem.value.workflow_status);
});

const requestUnlockEdit = async () => {
    const ok = await confirmAction({
        title: 'Buka Mode Edit Data Self-Asesmen?',
        text: 'Data ini dikirim langsung oleh Pengelola Dapur SPPG. Demi integritas & keamanan audit, pastikan perubahan yang Anda lakukan sesuai temuan verifikasi lapangan. Seluruh perubahan akan dicatat pada Audit Trail ISO.',
        confirmButtonText: 'Ya, Buka Mode Edit',
        cancelButtonText: 'Tetap Read-Only',
    });
    if (ok) {
        isEditUnlocked.value = true;
        notify.info('Mode Edit Aktif', 'Anda kini dapat memperbarui data indikator SPPG ini.');
    }
};

const submitForm = async () => {
    if (form.processing) return;
    if (!form.village_name.trim()) {
        notify.warning('Pekon / Kelurahan Wajib Diisi', 'Silakan pilih Pekon atau Kelurahan terlebih dahulu.');
        return;
    }
    const missing = EVIDENCE_CODES.filter((c) => !ind.value.evidence_photos?.[c]);
    if (missing.length > 0) {
        notify.warning(
            `Foto Dokumentasi Wajib Belum Lengkap (${uploadedEvidenceCount.value}/14)`,
            `Harap unggah foto dokumentasi untuk indikator: ${missing.join(', ')}.`
        );
        return;
    }
    if (props.userRole === 'pengelola_sppg') {
        const confirmed = await confirmAction({
            title: 'Kirim Formulir Self-Asesmen SPPG?',
            text: 'Pastikan seluruh 14 indikator, titik koordinat, dan 14 foto dokumentasi sudah benar. Setelah dikirim, formulir akan terkunci (Read-Only) dan tidak dapat diubah kembali kecuali dikembalikan untuk revisi oleh Kecamatan atau Kabupaten.',
            confirmButtonText: 'Ya, Yakin & Kirim Sekarang',
            cancelButtonText: 'Periksa Kembali',
        });
        if (!confirmed) return;
    }
    form.indicators_json = JSON.stringify(ind.value);
    const url = editingId.value ? `/admin/audit-sppg/${editingId.value}` : '/admin/audit-sppg';
    form.post(url, {
        preserveScroll: true,
        onSuccess: () => {
            showFormModal.value = false;
            notify.success('Tersimpan', 'Formulir Audit / Self-Asesmen SPPG MBG berhasil disimpan.');
        },
        onError: (errs: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errs)[0] || 'Periksa kembali isian formulir.');
        },
    });
};

const openVerify = (item: SppgAuditItem, stage: 'kecamatan' | 'kabupaten') => {
    verifyTarget.value = item;
    verifyStage.value = stage;
    verifyForm.decision = 'approve';
    verifyForm.notes = stage === 'kecamatan' ? item.kecamatan_notes || '' : item.kabupaten_notes || '';
};

const submitVerify = () => {
    if (!verifyTarget.value || verifyForm.processing) return;
    const endpoint =
        verifyStage.value === 'kecamatan'
            ? `/admin/audit-sppg/${verifyTarget.value.id}/verify-kecamatan`
            : `/admin/audit-sppg/${verifyTarget.value.id}/verify-kabupaten`;
    verifyForm.post(endpoint, {
        preserveScroll: true,
        onSuccess: () => {
            verifyTarget.value = null;
            notify.success('Validasi Disimpan', 'Status validasi bertingkat SPPG berhasil diperbarui.');
        },
        onError: () => {
            notify.error('Gagal', 'Terjadi kesalahan saat menyimpan verifikasi.');
        },
    });
};

const handleDelete = async (item: SppgAuditItem) => {
    const ok = await confirmAction({
        title: 'Hapus Data SPPG?',
        text: `Data "${item.sppg_name}" akan dihapus (soft-delete) dan dicatat ke Audit Trail ISO.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/audit-sppg/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Dihapus', 'Data SPPG berhasil dihapus.'),
    });
};

// ================= DINAMIS PEKON / KELURAHAN (KEMENDAGRI) =================
const villageOptions = ref<string[]>([]);
const isLoadingVillages = ref(false);

const fetchVillagesForDistrict = async (district: string) => {
    if (!district) {
        villageOptions.value = [];
        return;
    }
    isLoadingVillages.value = true;
    try {
        const res = await fetch(`/api/wilayah/pringsewu/pekon?kecamatan=${encodeURIComponent(district)}`, {
            headers: { Accept: 'application/json' },
        });
        if (res.ok) {
            const payload = await res.json();
            const list: string[] = Array.isArray(payload)
                ? payload.map((v: any) => (typeof v === 'string' ? v : v.name || v.nama || '')).filter(Boolean)
                : Array.isArray(payload?.villages)
                  ? payload.villages.map((v: any) => (typeof v === 'string' ? v : v.name || v.nama || '')).filter(Boolean)
                  : [];
            villageOptions.value = list;
            if (form.village_name && list.length > 0 && !list.includes(form.village_name)) {
                form.village_name = '';
            }
        }
    } catch {
        villageOptions.value = [];
    } finally {
        isLoadingVillages.value = false;
    }
};

watch(
    () => form.district_name,
    (newDistrict) => {
        if (showFormModal.value) {
            void fetchVillagesForDistrict(newDistrict);
        }
    }
);

// ================= MODAL INTERAKTIF (DRAG HEADER & MAXIMIZE) =================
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

const toggleMaximizeModal = async () => {
    isModalMaximized.value = !isModalMaximized.value;
    if (isModalMaximized.value) {
        modalOffset.value = { x: 0, y: 0 };
    }
    await nextTick();
    if (pickerMap) {
        setTimeout(() => pickerMap?.invalidateSize(), 150);
    }
};

// ================= SUPER ADMIN SPATIAL MAP =================
const adminMapRef = ref<HTMLElement | null>(null);
let adminMap: L.Map | null = null;
let pickerMap: L.Map | null = null;
const pickerMapRef = ref<HTMLElement | null>(null);

const createRedLocationPinIcon = () =>
    L.divIcon({
        className: 'sppg-red-pin-icon',
        html: `<div style="position:relative;width:36px;height:44px;display:flex;align-items:center;justify-content:center;filter:drop-shadow(0 4px 6px rgba(0,0,0,0.45));cursor:grab;">
            <svg xmlns="http://www.w3.org/2000/svg" width="36" height="44" viewBox="0 0 24 30" fill="none">
                <path d="M12 1C6.201 1 1.5 5.701 1.5 11.5C1.5 19.375 12 29 12 29C12 29 22.5 19.375 22.5 11.5C22.5 5.701 17.799 1 12 1Z" fill="#DC2626" stroke="#FFFFFF" stroke-width="2"/>
                <circle cx="12" cy="11.5" r="4.2" fill="#FFFFFF"/>
            </svg>
        </div>`,
        iconSize: [36, 44],
        iconAnchor: [18, 43],
    });

const initAdminSpatialMap = async () => {
    if (props.userRole !== 'super_admin' || !adminMapRef.value) return;
    if (adminMap) {
        adminMap.remove();
        adminMap = null;
    }
    adminMap = L.map(adminMapRef.value, { center: [-5.358, 104.985], zoom: 11, scrollWheelZoom: false });
    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '&copy; OpenStreetMap',
        maxZoom: 18,
    }).addTo(adminMap);

    // Garis Batas Wilayah 9 Kecamatan Kabupaten Pringsewu
    try {
        const kecRes = await fetch('/geojson/kecamatan.geojson');
        if (kecRes.ok && adminMap) {
            const kecData = await kecRes.json();
            L.geoJSON(kecData, {
                style: {
                    color: '#006c3a',
                    weight: 1.4,
                    dashArray: '4,4',
                    fillColor: '#10b981',
                    fillOpacity: 0.06,
                },
                onEachFeature: (feature: any, layer: L.Layer) => {
                    const nm = feature?.properties?.nm_kecamatan || feature?.properties?.NAMOBJ || 'Kecamatan';
                    layer.bindTooltip(`Kec. ${nm}`, {
                        sticky: true,
                        direction: 'center',
                        className: 'text-[11px] font-bold',
                    });
                },
            }).addTo(adminMap);
        }
    } catch {
        // ignore
    }

    // Garis Batas Luar Kabupaten Pringsewu
    try {
        const kabRes = await fetch('/geojson/kabupaten.geojson');
        if (kabRes.ok && adminMap) {
            const kabData = await kabRes.json();
            L.geoJSON(kabData, {
                interactive: false,
                style: {
                    color: '#024425',
                    weight: 2.6,
                    fillOpacity: 0,
                },
            }).addTo(adminMap);
        }
    } catch {
        // ignore
    }

    for (const a of props.audits) {
        if (a.latitude == null || a.longitude == null) continue;
        const color = a.grade === 'Grade A' ? '#024425' : a.grade === 'Grade B' ? '#D97706' : '#DC2626';
        L.circleMarker([a.latitude, a.longitude], {
            radius: 9,
            fillColor: color,
            color: '#ffffff',
            weight: 2.5,
            fillOpacity: 0.92,
        })
            .addTo(adminMap)
            .bindPopup(
                `<div style="font-family:sans-serif;font-size:12px;line-height:1.4">
                    <strong>${a.sppg_name}</strong><br/>
                    Kec. ${a.district_name}${a.village_name ? ` • ${a.village_name}` : ''} • <strong>${a.total_score}% (${a.grade})</strong><br/>
                    Status: ${workflowBadge(a.workflow_status).label}
                </div>`
            );
    }
};

watch(showMapPicker, async (open) => {
    if (!open) {
        if (pickerMap) {
            pickerMap.remove();
            pickerMap = null;
        }
        return;
    }
    await nextTick();
    if (!pickerMapRef.value) return;
    const lat = form.latitude ?? -5.3585;
    const lng = form.longitude ?? 104.9744;
    pickerMap = L.map(pickerMapRef.value, { center: [lat, lng], zoom: 14 });
    L.tileLayer(
        'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}',
        { attribution: 'Esri Satellite' }
    ).addTo(pickerMap);

    // Draggable Red Location Pin (geser pin untuk menentukan titik koordinat)
    const marker = L.marker([lat, lng], {
        draggable: true,
        icon: createRedLocationPinIcon(),
        title: 'Geser pin merah ke lokasi dapur SPPG',
    }).addTo(pickerMap);

    marker.on('drag', () => {
        const pos = marker.getLatLng();
        form.latitude = Number(pos.lat.toFixed(6));
        form.longitude = Number(pos.lng.toFixed(6));
    });
    marker.on('dragend', () => {
        const pos = marker.getLatLng();
        form.latitude = Number(pos.lat.toFixed(6));
        form.longitude = Number(pos.lng.toFixed(6));
        pickerMap?.panTo(pos);
    });
});

onMounted(() => {
    void initAdminSpatialMap();
});

onUnmounted(() => {
    stopModalDrag();
    if (adminMap) adminMap.remove();
    if (pickerMap) pickerMap.remove();
});
</script>

<template>
    <Head title="Audit Kelayakan SPPG (MBG) - BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Audit SPPG (MBG)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Program Makan Bergizi Gratis (MBG) • Validasi Bertingkat BGN
                    </span>
                    <h1 class="text-xl font-extrabold text-slate-900">
                        {{
                            props.userRole === 'pengelola_sppg'
                                ? 'Self-Asesmen Dapur SPPG (MBG)'
                                : props.userRole === 'admin_kecamatan'
                                  ? `Monitoring & Audit SPPG — Kec. ${props.userDistrict || ''}`
                                  : 'Validasi Kabupaten & Peta Spasial SPPG (MBG)'
                        }}
                    </h1>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Alur bertahap: <strong>1. Self-Asesmen Pengelola SPPG</strong> → <strong>2. Verifikasi / Audit Langsung Kecamatan</strong> → <strong>3. Pengesahan Kabupaten &amp; Terbit Publik</strong>.
                    </p>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <button
                        type="button"
                        :disabled="isPengelolaCreateDisabled"
                        :title="
                            isPengelolaCreateDisabled
                                ? 'Self-Asesmen sudah terkirim & terkunci. Pengajuan ulang hanya terbuka bila status dikembalikan untuk revisi.'
                                : ''
                        "
                        class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] disabled:bg-slate-300 disabled:text-slate-500 disabled:cursor-not-allowed text-white text-xs font-bold shadow-xs cursor-pointer transition-colors"
                        @click="openCreate"
                    >
                        <Lock v-if="isPengelolaCreateDisabled" class="w-4 h-4" />
                        <Plus v-else class="w-4 h-4" />
                        <span>
                            {{
                                props.userRole === 'pengelola_sppg'
                                    ? isPengelolaCreateDisabled
                                        ? 'Self-Asesmen Sudah Terkirim'
                                        : 'Isi Self-Asesmen SPPG'
                                    : props.userRole === 'super_admin'
                                      ? 'Audit Langsung Lapangan (Tim Kab.)'
                                      : 'Input Audit Langsung SPPG'
                            }}
                        </span>
                    </button>
                </div>
            </div>

            <!-- Panel Kontrol Kebijakan Super Admin: Izinkan / Kunci Edit Data oleh Admin Kecamatan -->
            <div
                v-if="props.userRole === 'super_admin'"
                class="bg-white rounded-xl border border-emerald-200/90 px-5 py-3.5 shadow-2xs flex flex-col sm:flex-row sm:items-center justify-between gap-3"
            >
                <div class="flex items-start gap-2.5">
                    <ShieldCheck class="w-5 h-5 text-[#006c3a] shrink-0 mt-0.5" />
                    <div>
                        <h3 class="text-xs font-extrabold text-[#024425]">
                            Kontrol Hak Edit Admin Kecamatan pada Form Self-Asesmen SPPG
                        </h3>
                        <p class="text-[11px] text-slate-500 mt-0.5">
                            Saat ini:
                            <strong :class="props.allowKecamatanEdit ? 'text-emerald-700' : 'text-amber-700'">
                                {{ props.allowKecamatanEdit ? 'DIIZINKAN (Tombol Edit Data tampil untuk Admin Kecamatan)' : 'DIKUNCI / READ-ONLY (Admin Kecamatan hanya bisa melihat & verifikasi)' }}
                            </strong>
                        </p>
                    </div>
                </div>
                <button
                    type="button"
                    :disabled="togglingKecamatanEdit"
                    :class="[
                        props.allowKecamatanEdit
                            ? 'bg-emerald-700 hover:bg-emerald-800 text-white'
                            : 'bg-slate-200 hover:bg-slate-300 text-slate-800',
                        'inline-flex items-center justify-center gap-2 px-4 py-2 rounded-lg text-xs font-bold cursor-pointer transition-colors shrink-0 disabled:opacity-60',
                    ]"
                    @click="toggleKecamatanEditPolicy"
                >
                    <Loader2 v-if="togglingKecamatanEdit" class="w-3.5 h-3.5 animate-spin" />
                    <span>{{ props.allowKecamatanEdit ? 'Aktif — Nonaktifkan Edit Kec.' : 'Nonaktif — Izinkan Edit Kec.' }}</span>
                </button>
            </div>

            <!-- KPI Cards -->
            <div class="grid grid-cols-2 lg:grid-cols-5 gap-3.5">
                <div class="bg-white rounded-xl border border-slate-200 p-4">
                    <span class="text-[11px] font-bold text-slate-500">Total SPPG</span>
                    <p class="text-2xl font-extrabold text-[#024425] mt-1 tabular-nums">{{ props.stats.total }}</p>
                </div>
                <div class="bg-white rounded-xl border border-amber-200/80 p-4">
                    <span class="text-[11px] font-bold text-amber-700">Tunggu Kecamatan</span>
                    <p class="text-2xl font-extrabold text-amber-700 mt-1 tabular-nums">{{ props.stats.waiting_kecamatan }}</p>
                </div>
                <div class="bg-white rounded-xl border border-sky-200/80 p-4">
                    <span class="text-[11px] font-bold text-sky-700">Tunggu Kabupaten</span>
                    <p class="text-2xl font-extrabold text-sky-700 mt-1 tabular-nums">{{ props.stats.waiting_kabupaten }}</p>
                </div>
                <div class="bg-white rounded-xl border border-emerald-200/80 p-4">
                    <span class="text-[11px] font-bold text-[#006c3a]">Terbit Publik</span>
                    <p class="text-2xl font-extrabold text-[#006c3a] mt-1 tabular-nums">{{ props.stats.published }}</p>
                </div>
                <div class="bg-white rounded-xl border border-slate-200 p-4">
                    <span class="text-[11px] font-bold text-slate-500">Predikat Grade A</span>
                    <p class="text-2xl font-extrabold text-slate-900 mt-1 tabular-nums">{{ props.stats.grade_a }}</p>
                </div>
            </div>

            <!-- SUPER ADMIN SPATIAL MAP OF ALL SPPG KITCHENS -->
            <div v-if="props.userRole === 'super_admin'" class="bg-white rounded-xl border border-slate-200 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <div class="flex items-center gap-2">
                        <MapPin class="w-4 h-4 text-[#006c3a]" />
                        <h2 class="text-sm font-extrabold text-[#024425]">
                            Peta Spasial Persebaran Dapur SPPG (MBG) Kabupaten Pringsewu
                        </h2>
                    </div>
                    <div class="flex items-center gap-3 text-[11px] font-bold">
                        <span class="inline-flex items-center gap-1"><span class="w-2.5 h-2.5 rounded-full bg-[#024425]" />Grade A (&ge;85%)</span>
                        <span class="inline-flex items-center gap-1"><span class="w-2.5 h-2.5 rounded-full bg-amber-600" />Grade B (70-84%)</span>
                        <span class="inline-flex items-center gap-1"><span class="w-2.5 h-2.5 rounded-full bg-rose-600" />Grade D (&lt;70%)</span>
                    </div>
                </div>
                <div ref="adminMapRef" class="w-full h-[300px] z-10" />
            </div>

            <!-- Filter & Table -->
            <div class="bg-white rounded-xl border border-slate-200 shadow-2xs overflow-hidden">
                <div class="p-4 border-b border-slate-100 flex flex-wrap items-center justify-between gap-3">
                    <div class="relative flex-1 min-w-[220px] max-w-sm">
                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari nama SPPG, ID 8 digit, kecamatan..."
                            class="w-full pl-8 pr-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <select v-if="props.userRole === 'super_admin'" v-model="districtFilter" class="px-3 py-2 rounded-lg border border-slate-300 text-xs bg-white">
                            <option value="all">Semua Kecamatan</option>
                            <option v-for="d in districts" :key="d" :value="d">Kec. {{ d }}</option>
                        </select>
                        <select v-model="statusFilter" class="px-3 py-2 rounded-lg border border-slate-300 text-xs bg-white">
                            <option value="all">Semua Tahap Validasi</option>
                            <option value="self_assessment_submitted">Menunggu Verifikasi Kecamatan</option>
                            <option value="kecamatan_verified">Menunggu Pengesahan Kabupaten</option>
                            <option value="published">Terbit Publik (Sah)</option>
                            <option value="kecamatan_revision">Revisi Kecamatan</option>
                            <option value="kabupaten_revision">Revisi Kabupaten</option>
                        </select>
                    </div>
                </div>

                <div class="overflow-x-auto">
                    <table class="w-full text-left border-collapse text-xs">
                        <thead>
                            <tr class="bg-slate-50 border-b border-slate-200 text-[11px] font-extrabold uppercase text-slate-600">
                                <th class="py-3 px-4">Dapur SPPG &amp; Wilayah</th>
                                <th class="py-3 px-4 text-center">Skor BGN</th>
                                <th class="py-3 px-4">Tahap Validasi</th>
                                <th class="py-3 px-4">Kapasitas</th>
                                <th class="py-3 px-4 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-100">
                            <tr v-for="a in filteredAudits" :key="a.id" class="hover:bg-emerald-50/30">
                                <td class="py-3.5 px-4">
                                    <div class="flex flex-wrap items-center gap-1.5">
                                        <span class="font-extrabold text-slate-900">{{ a.sppg_name }}</span>
                                        <span class="px-1.5 py-0.5 rounded bg-slate-100 border border-slate-200 text-[10px] font-mono font-extrabold text-slate-700">
                                            v{{ a.audit_version || 1 }}
                                        </span>
                                        <span
                                            v-if="a.is_latest && a.workflow_status === 'published'"
                                            class="px-1.5 py-0.5 rounded bg-emerald-50 border border-emerald-200 text-[9.5px] font-extrabold text-[#024425]"
                                        >
                                            Versi Terbaru Publik
                                        </span>
                                        <span
                                            v-else-if="a.is_latest === false"
                                            class="px-1.5 py-0.5 rounded bg-slate-100 border border-slate-200 text-[9.5px] font-bold text-slate-500"
                                        >
                                            Riwayat Lama
                                        </span>
                                    </div>
                                    <div class="text-[11px] text-slate-500 mt-0.5">
                                        ID: <span class="font-mono font-bold">{{ a.sppg_id_code }}</span> • Kec. {{ a.district_name }}
                                        <span v-if="a.village_name"> • Pekon {{ a.village_name }}</span>
                                    </div>
                                    <div v-if="a.kecamatan_notes || a.kabupaten_notes" class="text-[11px] text-amber-800 bg-amber-50/80 border border-amber-200/70 rounded px-2 py-1 mt-1.5 max-w-md">
                                        <strong>Catatan:</strong> {{ a.kabupaten_notes || a.kecamatan_notes }}
                                    </div>
                                </td>
                                <td class="py-3.5 px-4 text-center">
                                    <div class="text-sm font-black text-[#024425] tabular-nums">{{ a.total_score.toFixed(1) }}%</div>
                                    <span :class="[gradeBadge(a.grade), 'inline-block mt-0.5 px-2 py-0.5 rounded-xs text-[10px] font-extrabold']">
                                        {{ a.grade }}
                                    </span>
                                </td>
                                <td class="py-3.5 px-4">
                                    <span :class="[workflowBadge(a.workflow_status).cls, 'inline-block px-2.5 py-1 rounded-md border text-[10px] font-bold']">
                                        {{ workflowBadge(a.workflow_status).label }}
                                    </span>
                                    <div class="text-[10px] text-slate-400 mt-1">
                                        {{ a.assessment_mode === 'self_assessment' ? 'Self-Asesmen Pengelola' : 'Audit Lapangan Langsung' }}
                                    </div>
                                </td>
                                <td class="py-3.5 px-4 whitespace-nowrap font-bold text-slate-700 tabular-nums">
                                    {{ a.beneficiary_count.toLocaleString('id-ID') }} PM/hari
                                </td>
                                <td class="py-3.5 px-4 text-right whitespace-nowrap">
                                    <div class="inline-flex items-center gap-1.5">
                                        <a
                                            :href="`/audit-sppg/${a.id}/pdf`"
                                            target="_blank"
                                            title="Unduh / Cetak Formulir PDF Standar BGN"
                                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md border border-slate-200 bg-white hover:bg-slate-50 text-slate-700 text-[11px] font-bold"
                                        >
                                            <FileText class="w-3.5 h-3.5 text-[#006c3a]" />
                                            <span>PDF</span>
                                        </a>
                                        <button
                                            v-if="
                                                (props.userRole === 'super_admin' || props.userRole === 'admin_kecamatan') &&
                                                a.workflow_status === 'published' &&
                                                a.is_latest !== false
                                            "
                                            type="button"
                                            title="Buat Audit Versi Baru (Audit Tahunan / Berkala) tanpa menghapus riwayat lama"
                                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md border border-emerald-300 bg-emerald-50 hover:bg-emerald-100 text-[#024425] text-[11px] font-bold cursor-pointer transition-colors"
                                            @click="openNewVersion(a)"
                                        >
                                            <RefreshCw class="w-3.5 h-3.5 text-[#006c3a]" />
                                            <span>Versi Baru</span>
                                        </button>
                                        <button
                                            type="button"
                                            title="Lihat Detail, Foto Dokumentasi, Ubah & Verifikasi"
                                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold cursor-pointer transition-colors"
                                            @click="openEdit(a)"
                                        >
                                            <Eye class="w-3.5 h-3.5" />
                                            <span>Detail</span>
                                        </button>
                                        <button
                                            v-if="props.userRole === 'super_admin'"
                                            type="button"
                                            class="p-1.5 rounded-md border border-rose-200 text-rose-600 hover:bg-rose-50 cursor-pointer"
                                            @click="handleDelete(a)"
                                        >
                                            <Trash2 class="w-3.5 h-3.5" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                            <tr v-if="filteredAudits.length === 0">
                                <td colspan="5" class="py-10 text-center text-slate-400">
                                    Belum ada data SPPG pada filter ini.
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </div>
        </div>

        <!-- MODAL FORM SELF-ASESMEN / AUDIT LANGSUNG (14 INDIKATOR BGN + PANDUAN) -->
        <Teleport to="body">
            <div v-if="showFormModal" class="fixed inset-0 z-[100] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-2 sm:p-4">
                <form
                    @submit.prevent="submitForm"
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
                    <!-- Sticky Header dengan Background Tapis Lampung & Fitur Drag + Maximize -->
                    <div
                        class="relative px-5 py-4 bg-[#024425] text-white flex items-center justify-between gap-4 shrink-0 overflow-hidden select-none"
                        :class="isModalMaximized ? 'cursor-default' : 'cursor-grab active:cursor-grabbing'"
                        @mousedown="startModalDrag"
                    >
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            aria-hidden="true"
                            class="absolute inset-0 w-full h-full object-cover opacity-30 pointer-events-none"
                        />
                        <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/92 via-[#024425]/80 to-[#006c3a]/70 pointer-events-none" />

                        <div class="relative z-10 min-w-0">
                            <div class="flex items-center gap-2">
                                <Move v-if="!isModalMaximized" class="w-3.5 h-3.5 text-emerald-300/80 shrink-0" />
                                <h3 class="text-sm sm:text-base font-extrabold truncate">
                                    {{ editingId ? 'Perbarui Penilaian SPPG (14 Indikator BGN)' : 'Formulir Self-Asesmen / Audit SPPG (MBG)' }}
                                </h3>
                            </div>
                            <p class="text-[11px] text-emerald-100 mt-0.5">
                                Estimasi Skor Live: <strong>{{ liveScore.total }}% ({{ liveScore.grade }})</strong> • Rasio Kompor: <strong>{{ liveScore.ratio }}x</strong>
                                <span v-if="!isModalMaximized" class="hidden sm:inline text-emerald-200/80"> • Seret header untuk memindahkan modal</span>
                            </p>
                        </div>

                        <div class="relative z-10 flex items-center gap-1.5 shrink-0">
                            <button
                                type="button"
                                :title="isModalMaximized ? 'Kembalikan ukuran semula' : 'Perbesar modal (Maximize)'"
                                class="p-1.5 rounded-lg bg-black/25 hover:bg-black/45 text-white cursor-pointer transition-colors"
                                @click="toggleMaximizeModal"
                            >
                                <Minimize2 v-if="isModalMaximized" class="w-4 h-4" />
                                <Maximize2 v-else class="w-4 h-4" />
                            </button>
                            <button
                                type="button"
                                title="Tutup formulir"
                                class="p-1.5 rounded-lg bg-black/25 hover:bg-rose-600 text-white cursor-pointer transition-colors"
                                @click="showFormModal = false"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <!-- Scrollable Form Body -->
                    <div class="p-5 sm:p-6 overflow-y-auto space-y-6 text-xs">
                        <!-- Banner Keamanan Read-Only untuk Self-Asesmen SPPG (Super Admin / Admin Kecamatan) -->
                        <div
                            v-if="isSelfAssessmentReadOnly"
                            class="p-3.5 rounded-xl bg-amber-50 border border-amber-200 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                        >
                            <div class="flex items-start gap-2.5 text-amber-900">
                                <Lock class="w-4 h-4 text-amber-700 shrink-0 mt-0.5" />
                                <div>
                                    <strong class="block text-xs">Mode Lihat Detail (Read-Only) — Data Self-Asesmen SPPG</strong>
                                    <span class="text-[11px] text-amber-800/90">
                                        Formulir ini dikirim langsung oleh Pengelola Dapur SPPG dan dikunci untuk menjaga keaslian data.
                                        <template v-if="canShowUnlockEditButton">
                                            Anda dapat langsung melakukan Verifikasi / Pengesahan di bawah, atau klik <strong>Edit Data</strong> bila perlu koreksi lapangan.
                                        </template>
                                        <template v-else>
                                            Kebijakan Super Admin saat ini menonaktifkan pengeditan data oleh Admin Kecamatan — silakan lakukan Verifikasi atau kembalikan untuk Revisi bila diperlukan.
                                        </template>
                                    </span>
                                </div>
                            </div>
                            <button
                                v-if="canShowUnlockEditButton"
                                type="button"
                                class="inline-flex items-center justify-center gap-1.5 px-3.5 py-2 rounded-lg bg-amber-700 hover:bg-amber-800 text-white text-xs font-bold cursor-pointer shrink-0 transition-colors"
                                @click="requestUnlockEdit"
                            >
                                <Pencil class="w-3.5 h-3.5" />
                                <span>Edit Data</span>
                            </button>
                        </div>

                        <!-- Banner Read-Only untuk Pengelola SPPG jika formulir sudah dikirim -->
                        <div
                            v-else-if="isPengelolaReadOnly"
                            class="p-3.5 rounded-xl bg-slate-100 border border-slate-200 flex items-start gap-2.5 text-slate-700"
                        >
                            <Lock class="w-4 h-4 text-slate-500 shrink-0 mt-0.5" />
                            <div>
                                <strong class="block text-xs text-slate-900">Formulir Self-Asesmen Terkunci (Read-Only)</strong>
                                <span class="text-[11px] text-slate-600">
                                    Penilaian Anda sudah dikirim dan sedang dalam proses verifikasi / telah diterbitkan. Perubahan hanya dapat dilakukan apabila status dikembalikan untuk <strong>Revisi</strong> oleh Kecamatan atau Kabupaten.
                                </span>
                            </div>
                        </div>

                        <fieldset :disabled="!canEditCurrentModal" class="space-y-6 min-w-0">
                        <!-- Identitas Dapur -->
                        <div class="space-y-3">
                            <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] border-b border-slate-100 pb-2">
                                A. Identitas &amp; Lokasi Spasial Dapur SPPG
                            </h4>
                            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
                                <div class="sm:col-span-2">
                                    <label class="block font-bold text-slate-700 mb-1">Nama Dapur SPPG *</label>
                                    <input v-model="form.sppg_name" type="text" required placeholder="SPPG Sentra Gizi ..." class="w-full px-3 py-2 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">ID SPPG (8 Digit) *</label>
                                    <input v-model="form.sppg_id_code" type="text" required placeholder="18020101" class="w-full px-3 py-2 rounded-lg border border-slate-300 font-mono outline-none focus:border-[#006c3a]" />
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">Kecamatan *</label>
                                    <select v-model="form.district_name" required :disabled="props.userRole !== 'super_admin'" class="w-full px-3 py-2 rounded-lg border border-slate-300 bg-white disabled:bg-slate-100">
                                        <option v-for="d in districts" :key="d" :value="d">{{ d }}</option>
                                    </select>
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">
                                        Pekon / Kelurahan *
                                        <span v-if="isLoadingVillages" class="text-[10px] font-normal text-[#006c3a] ml-1">(Memuat...)</span>
                                    </label>
                                    <select
                                        v-if="villageOptions.length > 0"
                                        v-model="form.village_name"
                                        required
                                        class="w-full px-3 py-2 rounded-lg border border-slate-300 bg-white outline-none focus:border-[#006c3a]"
                                    >
                                        <option value="" disabled>-- Pilih Pekon / Kelurahan --</option>
                                        <option v-for="v in villageOptions" :key="v" :value="v">{{ v }}</option>
                                    </select>
                                    <input
                                        v-else
                                        v-model="form.village_name"
                                        type="text"
                                        required
                                        placeholder="Pilih kecamatan terlebih dahulu..."
                                        class="w-full px-3 py-2 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]"
                                    />
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">Kapasitas Penerima (PM/Hari) *</label>
                                    <input v-model.number="form.beneficiary_count" type="number" min="1" required class="w-full px-3 py-2 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                                </div>
                                <div class="sm:col-span-2">
                                    <label class="block font-bold text-slate-700 mb-1">Alamat Lengkap Dapur</label>
                                    <input v-model="form.address" type="text" class="w-full px-3 py-2 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">Tipe SPPG</label>
                                    <select v-model="form.sppg_type" class="w-full px-3 py-2 rounded-lg border border-slate-300 bg-white">
                                        <option value="BGN">BGN</option>
                                        <option value="Mandiri">Mandiri</option>
                                        <option value="Khusus">Khusus</option>
                                        <option value="Terpencil">Terpencil</option>
                                        <option value="Sekolah Rakyat">Sekolah Rakyat</option>
                                    </select>
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">Latitude</label>
                                    <input v-model.number="form.latitude" type="number" step="0.000001" class="w-full px-3 py-2 rounded-lg border border-slate-300 font-mono" />
                                </div>
                                <div>
                                    <label class="block font-bold text-slate-700 mb-1">Longitude</label>
                                    <input v-model.number="form.longitude" type="number" step="0.000001" class="w-full px-3 py-2 rounded-lg border border-slate-300 font-mono" />
                                </div>
                                <div class="flex items-end">
                                    <button type="button" class="w-full inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-lg bg-emerald-50 hover:bg-emerald-100 border border-emerald-200 text-[#024425] font-bold cursor-pointer" @click="showMapPicker = !showMapPicker">
                                        <MapPin class="w-3.5 h-3.5 text-rose-600" />
                                        <span>{{ showMapPicker ? 'Tutup Peta Satelit' : 'Pilih Pin di Peta Satelit' }}</span>
                                    </button>
                                </div>
                            </div>
                            <div v-if="showMapPicker" class="rounded-xl overflow-hidden border border-emerald-300 bg-emerald-50/50">
                                <div class="px-3.5 py-2.5 bg-emerald-50 border-b border-emerald-200 flex items-start gap-2 text-[11px] text-[#024425]">
                                    <Info class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                                    <div>
                                        <strong>Panduan Menentukan Titik Koordinat:</strong>
                                        Klik tahan lalu <strong>geser (drag) pin lokasi warna merah</strong> pada peta satelit ke posisi bangunan dapur SPPG Anda. Koordinat Latitude &amp; Longitude otomatis terisi saat pin digeser.
                                    </div>
                                </div>
                                <div ref="pickerMapRef" class="w-full h-64" />
                            </div>
                        </div>

                        <!-- B. 14 Indikator Resmi BGN -->
                        <div class="space-y-3">
                            <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-2">
                                <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                    B. Checklist 14 Indikator Resmi BGN (Total Bobot 100%)
                                </h4>
                                <div class="flex items-center gap-2">
                                    <span
                                        :class="[
                                            uploadedEvidenceCount === 14
                                                ? 'bg-emerald-50 text-emerald-800 border-emerald-200'
                                                : 'bg-amber-50 text-amber-800 border-amber-200',
                                            'px-2.5 py-0.5 rounded-md border text-[10.5px] font-extrabold',
                                        ]"
                                    >
                                        Foto Dokumentasi Wajib: {{ uploadedEvidenceCount }}/14
                                    </span>
                                    <span class="text-[11px] text-slate-500 hidden sm:inline">Klik <strong>Panduan</strong> di setiap indikator</span>
                                </div>
                            </div>

                            <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5">
                                <!-- 01 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">01. Legalitas Dokumen (12%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(1)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <label class="flex items-center gap-2"><input v-model="ind.has_slhs" type="checkbox" class="accent-[#024425]" /><span>Memiliki SLHS Aktif (6%)</span></label>
                                    <label class="flex items-center gap-2"><input v-model="ind.has_halal" type="checkbox" class="accent-[#024425]" /><span>Memiliki Sertifikat Halal Aktif (6%)</span></label>
                                    <SppgEvidenceUpload code="01" v-model="ind.evidence_photos['01']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 02 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">02. Staff di SPPG (5%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(2)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="flex flex-wrap gap-3">
                                        <label class="flex items-center gap-1.5"><input v-model="ind.head_present" type="checkbox" class="accent-[#024425]" /><span>Kepala SPPG (2%)</span></label>
                                        <label class="flex items-center gap-1.5"><input v-model="ind.finance_present" type="checkbox" class="accent-[#024425]" /><span>Keuangan (1%)</span></label>
                                    </div>
                                    <select v-model="ind.nutritionist_status" class="w-full px-2.5 py-1.5 rounded-md border border-slate-300 bg-white">
                                        <option value="ada_gizi">Pengawas Gizi: Ahli Gizi (2%)</option>
                                        <option value="ada_tekpang">Pengawas Gizi: Tekpang (1%)</option>
                                        <option value="tidak_ada">Pengawas Gizi: Tidak Ada (0%)</option>
                                    </select>
                                    <SppgEvidenceUpload code="02" v-model="ind.evidence_photos['02']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 03 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">03. Chef Profesional (6%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(3)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <label class="flex items-center gap-2"><input v-model="ind.chef_present" type="checkbox" class="accent-[#024425]" /><span>Chef Hadir di Lokasi (3%)</span></label>
                                    <label class="flex items-center gap-2"><input v-model="ind.chef_has_experience" type="checkbox" class="accent-[#024425]" /><span>Pengalaman / Paklaring &ge; 1 Thn (3%)</span></label>
                                    <SppgEvidenceUpload code="03" v-model="ind.evidence_photos['03']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 04 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">04. Sumber Air Minum (7%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(4)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <select v-model="ind.drinking_water_source" class="w-full px-2.5 py-1.5 rounded-md border border-slate-300 bg-white">
                                        <option value="ro">Air RO Teruji (7%)</option>
                                        <option value="galon">Air Galon Kemasan (6%)</option>
                                        <option value="pdam">PDAM (4%)</option>
                                        <option value="sumur">Sumur / Lainnya (0%)</option>
                                    </select>
                                    <SppgEvidenceUpload code="04" v-model="ind.evidence_photos['04']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 05 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">05. Sumber Air Masak (9%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(5)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <select v-model="ind.cooking_water_source" class="w-full px-2.5 py-1.5 rounded-md border border-slate-300 bg-white">
                                        <option value="ro">Air RO Teruji (9%)</option>
                                        <option value="galon">Air Galon Kemasan (8%)</option>
                                        <option value="pdam">PDAM (6%)</option>
                                        <option value="sumur">Sumur / Lainnya (2%)</option>
                                    </select>
                                    <SppgEvidenceUpload code="05" v-model="ind.evidence_photos['05']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 06 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">06. Rantai Dingin (11%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(6)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="grid grid-cols-2 gap-2">
                                        <select v-model="ind.chiller_status" class="px-2 py-1.5 rounded-md border border-slate-300 bg-white">
                                            <option value="optimal_le_5">Chiller &le; 5°C (5%)</option>
                                            <option value="above_5">Chiller &gt; 5°C (3%)</option>
                                            <option value="not_working">Chiller Rusak (0%)</option>
                                        </select>
                                        <select v-model="ind.freezer_status" class="px-2 py-1.5 rounded-md border border-slate-300 bg-white">
                                            <option value="optimal_le_minus18">Freezer &le; -18°C (6%)</option>
                                            <option value="above_minus18">Freezer &gt; -18°C (3%)</option>
                                            <option value="not_working">Freezer Rusak (0%)</option>
                                        </select>
                                    </div>
                                    <SppgEvidenceUpload code="06" v-model="ind.evidence_photos['06']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 07 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">07. Kompor &amp; Rasio PM (4%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(7)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="grid grid-cols-2 gap-2">
                                        <input v-model.number="ind.stove_high_pressure_count" type="number" min="0" placeholder="High Pressure" class="px-2 py-1.5 rounded-md border border-slate-300 bg-white" />
                                        <input v-model.number="ind.stove_low_pressure_count" type="number" min="0" placeholder="Low Pressure" class="px-2 py-1.5 rounded-md border border-slate-300 bg-white" />
                                    </div>
                                    <label class="flex items-center gap-2"><input v-model="ind.stove_all_working" type="checkbox" class="accent-[#024425]" /><span>Seluruh Kompor Berfungsi Baik</span></label>
                                    <SppgEvidenceUpload code="07" v-model="ind.evidence_photos['07']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 08 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">08. Sanitasi Dasar (12%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(8)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="flex flex-wrap gap-x-3 gap-y-1">
                                        <label class="inline-flex items-center gap-1"><input v-model="ind.sink_persiapan" type="checkbox" class="accent-[#024425]" />Persiapan</label>
                                        <label class="inline-flex items-center gap-1"><input v-model="ind.sink_pemorsian" type="checkbox" class="accent-[#024425]" />Pemorsian</label>
                                        <label class="inline-flex items-center gap-1"><input v-model="ind.sink_pengolahan" type="checkbox" class="accent-[#024425]" />Pengolahan</label>
                                        <label class="inline-flex items-center gap-1"><input v-model="ind.sink_kamar_mandi" type="checkbox" class="accent-[#024425]" />KM</label>
                                        <label class="inline-flex items-center gap-1"><input v-model="ind.sink_jalan_masuk" type="checkbox" class="accent-[#024425]" />Masuk</label>
                                    </div>
                                    <div class="flex gap-4 pt-1">
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.ipal_functioning" type="checkbox" class="accent-[#024425]" />IPAL Berfungsi (4%)</label>
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.grease_trap_functioning" type="checkbox" class="accent-[#024425]" />Grease Trap (2%)</label>
                                    </div>
                                    <SppgEvidenceUpload code="08" v-model="ind.evidence_photos['08']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 09 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">09. APAR &amp; Keselamatan (5%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(9)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="flex flex-wrap gap-3">
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.apar_available" type="checkbox" class="accent-[#024425]" />APAR Tersedia</label>
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.apar_is_valid" type="checkbox" class="accent-[#024425]" />Masa Berlaku Aktif (5%)</label>
                                    </div>
                                    <SppgEvidenceUpload code="09" v-model="ind.evidence_photos['09']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 10 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">10. Label Ompreng (3%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(10)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="flex flex-wrap gap-3">
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.label_has_time_limit" type="checkbox" class="accent-[#024425]" />Batas Waktu Konsumsi (1.5%)</label>
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.label_has_no_takeaway" type="checkbox" class="accent-[#024425]" />Larangan Bawa Pulang (1.5%)</label>
                                    </div>
                                    <SppgEvidenceUpload code="10" v-model="ind.evidence_photos['10']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 11 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">11. Luasan Lahan &amp; Bangunan (7%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(11)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <select v-model="ind.area_compliance" class="w-full px-2 py-1.5 rounded-md border border-slate-300 bg-white">
                                        <option value="sesuai">Luasan Sesuai Standar BGN (7%)</option>
                                        <option value="di_bawah_standar">Di Bawah Standar (3%)</option>
                                        <option value="tidak_sesuai">Tidak Sesuai (0%)</option>
                                    </select>
                                    <SppgEvidenceUpload code="11" v-model="ind.evidence_photos['11']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 12 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">12. Gudang Kering &amp; Basah (8%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(12)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="grid grid-cols-2 gap-2">
                                        <select v-model="ind.rack_dry_material" class="px-2 py-1.5 rounded-md border border-slate-300 bg-white">
                                            <option value="stainless">Rak Kering: Stainless</option>
                                            <option value="besi_plastik">Rak Kering: Besi/Plastik</option>
                                            <option value="lainnya">Rak Kering: Lainnya</option>
                                        </select>
                                        <select v-model="ind.rack_wet_material" class="px-2 py-1.5 rounded-md border border-slate-300 bg-white">
                                            <option value="stainless">Rak Basah: Stainless</option>
                                            <option value="besi_plastik">Rak Basah: Besi/Plastik</option>
                                            <option value="lainnya">Rak Basah: Lainnya</option>
                                        </select>
                                    </div>
                                    <SppgEvidenceUpload code="12" v-model="ind.evidence_photos['12']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 13 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">13. Alur Produksi &amp; Dokumentasi (8%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(13)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <select v-model="ind.production_flow_status" class="w-full px-2 py-1.5 rounded-md border border-slate-300 bg-white">
                                        <option value="sesuai_tanpa_catatan">Alur Sesuai Tanpa Catatan (8%)</option>
                                        <option value="sesuai_dengan_catatan">Alur Sesuai Dengan Catatan (6%)</option>
                                        <option value="tidak_sesuai">Tidak Sesuai (4%)</option>
                                        <option value="tidak_ada">Tidak Ada Video (0%)</option>
                                    </select>
                                    <SppgEvidenceUpload code="13" v-model="ind.evidence_photos['13']" :disabled="!canEditCurrentModal" />
                                </div>

                                <!-- 14 -->
                                <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 space-y-2">
                                    <div class="flex items-center justify-between">
                                        <span class="font-extrabold text-[#024425]">14. CCTV 10 Titik &amp; Internet (3%)</span>
                                        <button type="button" class="text-[10px] font-bold text-[#006c3a] inline-flex items-center gap-1 cursor-pointer" @click="openGuide(14)"><BookOpen class="w-3 h-3" />Panduan</button>
                                    </div>
                                    <div class="flex flex-wrap gap-3">
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.cctv_all_critical_points" type="checkbox" class="accent-[#024425]" />CCTV 10 Titik Kritis (1.5%)</label>
                                        <label class="inline-flex items-center gap-1.5"><input v-model="ind.internet_speed_test_available" type="checkbox" class="accent-[#024425]" />Internet Stabil (1.5%)</label>
                                    </div>
                                    <SppgEvidenceUpload code="14" v-model="ind.evidence_photos['14']" :disabled="!canEditCurrentModal" />
                                </div>
                            </div>

                            <!-- Opsi Khusus Tim Kabupaten (Audit Langsung Lapangan) -->
                            <div
                                v-if="props.userRole === 'super_admin' && !editingId"
                                class="p-3.5 rounded-xl bg-emerald-50 border border-emerald-200 flex items-start gap-2.5"
                            >
                                <input
                                    id="publish-immediately-chk"
                                    v-model="form.publish_immediately"
                                    type="checkbox"
                                    class="mt-0.5 accent-[#024425] w-4 h-4 shrink-0"
                                />
                                <label for="publish-immediately-chk" class="text-xs text-[#024425] cursor-pointer">
                                    <strong>Langsung Sahkan &amp; Terbitkan ke Peta Publik (Hasil Audit Lapangan Tim Kabupaten)</strong>
                                    <span class="block text-[11px] text-emerald-800/80 mt-0.5">
                                        Centang opsi ini bila Tim Kabupaten BAPPERIDA / Satgas MBG melakukan audit langsung ke lapangan sehingga hasil langsung terbit tanpa menunggu tahapan verifikasi ulang.
                                    </span>
                                </label>
                            </div>
                        </div>
                        </fieldset>
                    </div>

                    <!-- Sticky Footer dengan Tombol Verifikasi & Sahkan langsung di dalam Modal Detail -->
                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex flex-wrap items-center justify-between gap-3 shrink-0">
                        <span class="text-xs font-bold text-[#024425]">
                            Skor Total: {{ liveScore.total }}% ({{ liveScore.grade }}) • Foto: {{ uploadedEvidenceCount }}/14
                        </span>
                        <div class="flex flex-wrap items-center gap-2">
                            <button type="button" class="px-4 py-2 rounded-lg border border-slate-300 bg-white text-xs font-bold text-slate-700 cursor-pointer" @click="showFormModal = false">Batal</button>
                            <button
                                v-if="
                                    activeDetailItem &&
                                    (props.userRole === 'admin_kecamatan' || props.userRole === 'super_admin') &&
                                    (activeDetailItem.workflow_status === 'self_assessment_submitted' ||
                                        activeDetailItem.workflow_status === 'kecamatan_revision')
                                "
                                type="button"
                                class="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg bg-sky-700 hover:bg-sky-800 text-white text-xs font-bold cursor-pointer"
                                @click="openVerify(activeDetailItem, 'kecamatan')"
                            >
                                <CheckCircle2 class="w-3.5 h-3.5" />
                                <span>Verifikasi Kecamatan</span>
                            </button>
                            <button
                                v-if="
                                    activeDetailItem &&
                                    props.userRole === 'super_admin' &&
                                    (activeDetailItem.workflow_status === 'kecamatan_verified' ||
                                        activeDetailItem.workflow_status === 'kabupaten_revision')
                                "
                                type="button"
                                class="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg bg-emerald-700 hover:bg-emerald-800 text-white text-xs font-bold cursor-pointer"
                                @click="openVerify(activeDetailItem, 'kabupaten')"
                            >
                                <ShieldCheck class="w-3.5 h-3.5" />
                                <span>Sahkan &amp; Terbitkan</span>
                            </button>
                            <button
                                v-if="canEditCurrentModal"
                                type="submit"
                                :disabled="form.processing"
                                class="inline-flex items-center gap-1.5 px-5 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ form.processing ? 'Menyimpan...' : 'Simpan & Kirim Penilaian' }}</span>
                            </button>
                        </div>
                    </div>
                </form>
            </div>
        </Teleport>

        <!-- MODAL VERIFIKASI BERTINGKAT (KECAMATAN / KABUPATEN) -->
        <Teleport to="body">
            <div v-if="verifyTarget" class="fixed inset-0 z-[105] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-4" @click.self="verifyTarget = null">
                <form @submit.prevent="submitVerify" class="bg-white rounded-2xl border border-slate-200 shadow-2xl w-full max-w-lg overflow-hidden">
                    <div class="px-5 py-4 bg-[#024425] text-white flex items-center justify-between">
                        <div>
                            <h3 class="text-sm font-extrabold">
                                {{ verifyStage === 'kecamatan' ? 'Verifikasi Tingkat Kecamatan' : 'Pengesahan & Penerbitan Kabupaten' }}
                            </h3>
                            <p class="text-[11px] text-emerald-200 truncate">{{ verifyTarget.sppg_name }} ({{ verifyTarget.total_score }}% • {{ verifyTarget.grade }})</p>
                        </div>
                        <button type="button" class="p-1 text-white/80 hover:text-white cursor-pointer" @click="verifyTarget = null"><X class="w-4 h-4" /></button>
                    </div>
                    <div class="p-5 space-y-4 text-xs">
                        <div class="space-y-1.5">
                            <label class="block font-bold text-slate-700">Keputusan Validasi *</label>
                            <div class="grid grid-cols-2 gap-2.5">
                                <label :class="[verifyForm.decision === 'approve' ? 'border-[#024425] bg-emerald-50 text-[#024425]' : 'border-slate-200', 'p-3 rounded-lg border font-bold cursor-pointer flex items-center gap-2']">
                                    <input v-model="verifyForm.decision" type="radio" value="approve" class="accent-[#024425]" />
                                    <span>{{ verifyStage === 'kecamatan' ? 'Setujui & Teruskan ke Kab.' : 'Sahkan & Terbitkan Publik' }}</span>
                                </label>
                                <label :class="[verifyForm.decision === 'revise' ? 'border-rose-500 bg-rose-50 text-rose-700' : 'border-slate-200', 'p-3 rounded-lg border font-bold cursor-pointer flex items-center gap-2']">
                                    <input v-model="verifyForm.decision" type="radio" value="revise" class="accent-rose-600" />
                                    <span>Kembalikan untuk Revisi</span>
                                </label>
                            </div>
                        </div>
                        <div v-if="verifyStage === 'kabupaten'" class="space-y-1">
                            <label class="block font-bold text-slate-700">Pejabat Penandatangan Satgas Kabupaten</label>
                            <input v-model="verifyForm.satgas_leader_name" type="text" class="w-full px-3 py-2 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="space-y-1">
                            <label class="block font-bold text-slate-700">Catatan Verifikasi / Rekomendasi Lapangan</label>
                            <textarea v-model="verifyForm.notes" rows="3" placeholder="Tuliskan catatan pemeriksaan lapangan atau rekomendasi perbaikan..." class="w-full px-3 py-2 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>
                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end gap-2">
                        <button type="button" class="px-4 py-2 rounded-lg border border-slate-300 bg-white text-xs font-bold text-slate-700 cursor-pointer" @click="verifyTarget = null">Batal</button>
                        <button type="submit" :disabled="verifyForm.processing" class="px-4 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            {{ verifyForm.processing ? 'Memproses...' : 'Simpan Keputusan' }}
                        </button>
                    </div>
                </form>
            </div>
        </Teleport>

        <!-- OFFICIAL BGN GUIDE MODAL -->
        <SppgGuideModal
            :indicator-id="activeGuide?.id ?? null"
            :is-open="activeGuide !== null"
            @close="activeGuide = null"
        />
    </AdminLayout>
</template>

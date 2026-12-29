import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../wayfinder'
/**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
export const bapperida = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: bapperida.url(options),
    method: 'get',
})

bapperida.definition = {
    methods: ["get","head"],
    url: '/profil/bapperida',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
bapperida.url = (options?: RouteQueryOptions) => {
    return bapperida.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
bapperida.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: bapperida.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
bapperida.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: bapperida.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
    const bapperidaForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: bapperida.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
        bapperidaForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: bapperida.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::bapperida
 * @see app/Http/Controllers/Public/ProfileController.php:15
 * @route '/profil/bapperida'
 */
        bapperidaForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: bapperida.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    bapperida.form = bapperidaForm
/**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
export const visiMisi = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: visiMisi.url(options),
    method: 'get',
})

visiMisi.definition = {
    methods: ["get","head"],
    url: '/profil/visi-misi',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
visiMisi.url = (options?: RouteQueryOptions) => {
    return visiMisi.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
visiMisi.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: visiMisi.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
visiMisi.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: visiMisi.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
    const visiMisiForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: visiMisi.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
        visiMisiForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: visiMisi.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::visiMisi
 * @see app/Http/Controllers/Public/ProfileController.php:25
 * @route '/profil/visi-misi'
 */
        visiMisiForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: visiMisi.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    visiMisi.form = visiMisiForm
/**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
export const strukturOrganisasi = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: strukturOrganisasi.url(options),
    method: 'get',
})

strukturOrganisasi.definition = {
    methods: ["get","head"],
    url: '/profil/struktur-organisasi',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
strukturOrganisasi.url = (options?: RouteQueryOptions) => {
    return strukturOrganisasi.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
strukturOrganisasi.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: strukturOrganisasi.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
strukturOrganisasi.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: strukturOrganisasi.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
    const strukturOrganisasiForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: strukturOrganisasi.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
        strukturOrganisasiForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: strukturOrganisasi.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::strukturOrganisasi
 * @see app/Http/Controllers/Public/ProfileController.php:33
 * @route '/profil/struktur-organisasi'
 */
        strukturOrganisasiForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: strukturOrganisasi.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    strukturOrganisasi.form = strukturOrganisasiForm
/**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
export const tupoksi = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: tupoksi.url(options),
    method: 'get',
})

tupoksi.definition = {
    methods: ["get","head"],
    url: '/profil/tupoksi',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
tupoksi.url = (options?: RouteQueryOptions) => {
    return tupoksi.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
tupoksi.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: tupoksi.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
tupoksi.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: tupoksi.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
    const tupoksiForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: tupoksi.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
        tupoksiForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: tupoksi.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::tupoksi
 * @see app/Http/Controllers/Public/ProfileController.php:43
 * @route '/profil/tupoksi'
 */
        tupoksiForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: tupoksi.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    tupoksi.form = tupoksiForm
/**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
export const pejabat = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: pejabat.url(options),
    method: 'get',
})

pejabat.definition = {
    methods: ["get","head"],
    url: '/profil/pejabat',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
pejabat.url = (options?: RouteQueryOptions) => {
    return pejabat.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
pejabat.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: pejabat.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
pejabat.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: pejabat.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
    const pejabatForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: pejabat.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
        pejabatForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: pejabat.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::pejabat
 * @see app/Http/Controllers/Public/ProfileController.php:51
 * @route '/profil/pejabat'
 */
        pejabatForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: pejabat.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    pejabat.form = pejabatForm
/**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
export const statistikPegawai = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: statistikPegawai.url(options),
    method: 'get',
})

statistikPegawai.definition = {
    methods: ["get","head"],
    url: '/profil/statistik-pegawai',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
statistikPegawai.url = (options?: RouteQueryOptions) => {
    return statistikPegawai.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
statistikPegawai.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: statistikPegawai.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
statistikPegawai.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: statistikPegawai.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
    const statistikPegawaiForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: statistikPegawai.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
        statistikPegawaiForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: statistikPegawai.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::statistikPegawai
 * @see app/Http/Controllers/Public/ProfileController.php:61
 * @route '/profil/statistik-pegawai'
 */
        statistikPegawaiForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: statistikPegawai.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    statistikPegawai.form = statistikPegawaiForm
/**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
export const kontak = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: kontak.url(options),
    method: 'get',
})

kontak.definition = {
    methods: ["get","head"],
    url: '/profil/kontak',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
kontak.url = (options?: RouteQueryOptions) => {
    return kontak.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
kontak.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: kontak.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
kontak.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: kontak.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
    const kontakForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: kontak.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
        kontakForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: kontak.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\ProfileController::kontak
 * @see app/Http/Controllers/Public/ProfileController.php:69
 * @route '/profil/kontak'
 */
        kontakForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: kontak.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    kontak.form = kontakForm
const profile = {
    bapperida: Object.assign(bapperida, bapperida),
visiMisi: Object.assign(visiMisi, visiMisi),
strukturOrganisasi: Object.assign(strukturOrganisasi, strukturOrganisasi),
tupoksi: Object.assign(tupoksi, tupoksi),
pejabat: Object.assign(pejabat, pejabat),
statistikPegawai: Object.assign(statistikPegawai, statistikPegawai),
kontak: Object.assign(kontak, kontak),
}

export default profile
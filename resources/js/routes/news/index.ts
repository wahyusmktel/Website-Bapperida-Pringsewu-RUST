import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/berita',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::index
 * @see app/Http/Controllers/Public/PublicNewsController.php:100
 * @route '/berita'
 */
        indexForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    index.form = indexForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
export const umum = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: umum.url(options),
    method: 'get',
})

umum.definition = {
    methods: ["get","head"],
    url: '/berita/umum',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
umum.url = (options?: RouteQueryOptions) => {
    return umum.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
umum.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: umum.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
umum.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: umum.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
    const umumForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: umum.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
        umumForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: umum.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::umum
 * @see app/Http/Controllers/Public/PublicNewsController.php:155
 * @route '/berita/umum'
 */
        umumForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: umum.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    umum.form = umumForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
export const ppe = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ppe.url(options),
    method: 'get',
})

ppe.definition = {
    methods: ["get","head"],
    url: '/berita/ppe',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
ppe.url = (options?: RouteQueryOptions) => {
    return ppe.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
ppe.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ppe.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
ppe.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: ppe.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
    const ppeForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: ppe.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
        ppeForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ppe.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::ppe
 * @see app/Http/Controllers/Public/PublicNewsController.php:168
 * @route '/berita/ppe'
 */
        ppeForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ppe.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    ppe.form = ppeForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
export const ppm = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ppm.url(options),
    method: 'get',
})

ppm.definition = {
    methods: ["get","head"],
    url: '/berita/ppm',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
ppm.url = (options?: RouteQueryOptions) => {
    return ppm.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
ppm.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ppm.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
ppm.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: ppm.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
    const ppmForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: ppm.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
        ppmForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ppm.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::ppm
 * @see app/Http/Controllers/Public/PublicNewsController.php:181
 * @route '/berita/ppm'
 */
        ppmForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ppm.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    ppm.form = ppmForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
export const psda = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: psda.url(options),
    method: 'get',
})

psda.definition = {
    methods: ["get","head"],
    url: '/berita/psda',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
psda.url = (options?: RouteQueryOptions) => {
    return psda.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
psda.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: psda.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
psda.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: psda.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
    const psdaForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: psda.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
        psdaForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: psda.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::psda
 * @see app/Http/Controllers/Public/PublicNewsController.php:194
 * @route '/berita/psda'
 */
        psdaForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: psda.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    psda.form = psdaForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
export const ipw = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ipw.url(options),
    method: 'get',
})

ipw.definition = {
    methods: ["get","head"],
    url: '/berita/ipw',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
ipw.url = (options?: RouteQueryOptions) => {
    return ipw.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
ipw.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ipw.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
ipw.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: ipw.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
    const ipwForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: ipw.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
        ipwForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ipw.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::ipw
 * @see app/Http/Controllers/Public/PublicNewsController.php:207
 * @route '/berita/ipw'
 */
        ipwForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ipw.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    ipw.form = ipwForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
export const rida = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: rida.url(options),
    method: 'get',
})

rida.definition = {
    methods: ["get","head"],
    url: '/berita/rida',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
rida.url = (options?: RouteQueryOptions) => {
    return rida.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
rida.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: rida.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
rida.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: rida.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
    const ridaForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: rida.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
        ridaForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: rida.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::rida
 * @see app/Http/Controllers/Public/PublicNewsController.php:220
 * @route '/berita/rida'
 */
        ridaForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: rida.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    rida.form = ridaForm
/**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
export const show = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/berita/{slug}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
show.url = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { slug: args }
    }

    
    if (Array.isArray(args)) {
        args = {
                    slug: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        slug: args.slug,
                }

    return show.definition.url
            .replace('{slug}', parsedArgs.slug.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
show.get = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
show.head = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show.url(args, options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
    const showForm = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: show.url(args, options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
        showForm.get = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicNewsController::show
 * @see app/Http/Controllers/Public/PublicNewsController.php:233
 * @route '/berita/{slug}'
 */
        showForm.head = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    show.form = showForm
const news = {
    index: Object.assign(index, index),
umum: Object.assign(umum, umum),
ppe: Object.assign(ppe, ppe),
ppm: Object.assign(ppm, ppm),
psda: Object.assign(psda, psda),
ipw: Object.assign(ipw, ipw),
rida: Object.assign(rida, rida),
show: Object.assign(show, show),
}

export default news
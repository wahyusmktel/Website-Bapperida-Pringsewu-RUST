import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../wayfinder'
/**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
export const iid = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: iid.url(options),
    method: 'get',
})

iid.definition = {
    methods: ["get","head"],
    url: '/laporan/iid',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
iid.url = (options?: RouteQueryOptions) => {
    return iid.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
iid.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: iid.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
iid.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: iid.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
    const iidForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: iid.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
        iidForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: iid.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicReportController::iid
 * @see app/Http/Controllers/Public/PublicReportController.php:95
 * @route '/laporan/iid'
 */
        iidForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: iid.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    iid.form = iidForm
/**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
export const idsd = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: idsd.url(options),
    method: 'get',
})

idsd.definition = {
    methods: ["get","head"],
    url: '/laporan/idsd',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
idsd.url = (options?: RouteQueryOptions) => {
    return idsd.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
idsd.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: idsd.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
idsd.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: idsd.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
    const idsdForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: idsd.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
        idsdForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: idsd.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicReportController::idsd
 * @see app/Http/Controllers/Public/PublicReportController.php:115
 * @route '/laporan/idsd'
 */
        idsdForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: idsd.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    idsd.form = idsdForm
/**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
export const ipkd = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ipkd.url(options),
    method: 'get',
})

ipkd.definition = {
    methods: ["get","head"],
    url: '/laporan/ipkd',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
ipkd.url = (options?: RouteQueryOptions) => {
    return ipkd.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
ipkd.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: ipkd.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
ipkd.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: ipkd.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
    const ipkdForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: ipkd.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
        ipkdForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ipkd.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicReportController::ipkd
 * @see app/Http/Controllers/Public/PublicReportController.php:135
 * @route '/laporan/ipkd'
 */
        ipkdForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: ipkd.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    ipkd.form = ipkdForm
/**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
export const lakip = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: lakip.url(options),
    method: 'get',
})

lakip.definition = {
    methods: ["get","head"],
    url: '/laporan/lakip',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
lakip.url = (options?: RouteQueryOptions) => {
    return lakip.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
lakip.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: lakip.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
lakip.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: lakip.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
    const lakipForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: lakip.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
        lakipForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: lakip.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicReportController::lakip
 * @see app/Http/Controllers/Public/PublicReportController.php:155
 * @route '/laporan/lakip'
 */
        lakipForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: lakip.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    lakip.form = lakipForm
const reports = {
    iid: Object.assign(iid, iid),
idsd: Object.assign(idsd, idsd),
ipkd: Object.assign(ipkd, ipkd),
lakip: Object.assign(lakip, lakip),
}

export default reports
import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../wayfinder'
/**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/admin/indexes',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Admin\RegionalIndexController::index
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:19
 * @route '/admin/indexes'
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
* @see \App\Http\Controllers\Admin\RegionalIndexController::update
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:44
 * @route '/admin/indexes/{index}'
 */
export const update = (args: { index: string | { id: string } } | [index: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put"],
    url: '/admin/indexes/{index}',
} satisfies RouteDefinition<["put"]>

/**
* @see \App\Http\Controllers\Admin\RegionalIndexController::update
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:44
 * @route '/admin/indexes/{index}'
 */
update.url = (args: { index: string | { id: string } } | [index: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { index: args }
    }

            if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
            args = { index: args.id }
        }
    
    if (Array.isArray(args)) {
        args = {
                    index: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        index: typeof args.index === 'object'
                ? args.index.id
                : args.index,
                }

    return update.definition.url
            .replace('{index}', parsedArgs.index.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\RegionalIndexController::update
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:44
 * @route '/admin/indexes/{index}'
 */
update.put = (args: { index: string | { id: string } } | [index: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

    /**
* @see \App\Http\Controllers\Admin\RegionalIndexController::update
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:44
 * @route '/admin/indexes/{index}'
 */
    const updateForm = (args: { index: string | { id: string } } | [index: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: update.url(args, {
                    [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                        _method: 'PUT',
                        ...(options?.query ?? options?.mergeQuery ?? {}),
                    }
                }),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Admin\RegionalIndexController::update
 * @see app/Http/Controllers/Admin/RegionalIndexController.php:44
 * @route '/admin/indexes/{index}'
 */
        updateForm.put = (args: { index: string | { id: string } } | [index: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: update.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'PUT',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'post',
        })
    
    update.form = updateForm
const indexes = {
    index: Object.assign(index, index),
update: Object.assign(update, update),
}

export default indexes
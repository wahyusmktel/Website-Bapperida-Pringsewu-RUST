import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../../../../wayfinder'
/**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/penghargaan',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicAwardController::index
 * @see app/Http/Controllers/Public/PublicAwardController.php:16
 * @route '/penghargaan'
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
const PublicAwardController = { index }

export default PublicAwardController
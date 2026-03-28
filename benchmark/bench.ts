import { Bench } from 'tinybench'

import { Cache } from '../index.js'
import pm2ClusterCache from 'pm2-cluster-cache'

const bench = new Bench()
// const mixed_bench = new Bench();

const nativeCache = new Map()
const rustInMemoryCache = Cache.withInMemoryCache()
const rustSharedCache = Cache.withInMemoryCache()
const clusterCache = pm2ClusterCache.init({ storage: 'self' })

const key = 'pepa'
const value = 'geko'.repeat(1000)
const ttl = 10 ** 6

nativeCache.set(key, value)
rustInMemoryCache.set(key, value, ttl)
rustSharedCache.set(key, value, ttl)
clusterCache.set(key, value)

const mixedLoad = (cache: any, supportsTimestamps: boolean) => {
  const timestamp = performance.now().toString()
  const currValue = value + timestamp
  if (supportsTimestamps) {
    cache.set(key, currValue, ttl)
  } else {
    cache.set(key, currValue)
  }
  let current = cache.get(key)
  let tries = 0
  while (current != currValue) {
    current = cache.get(key)
    tries += 0
    if (tries == 1000) {
      console.log('Not updated on 1000 iterations, skipping')
      break
    }
  }
}

bench.add('Native cache', () => {
  nativeCache.get(key)
})

bench.add('Rust cache', () => {
  rustInMemoryCache.get(key)
})
bench.add('Rust shared cache', () => {
  rustSharedCache.get(key)
})

bench.add('pm2-cluster-cache inmemory', () => {
  clusterCache.get(key)
})

bench.add('Native cache mixed', () => {
  mixedLoad(nativeCache, false)
})

bench.add('Rust cache mixed', () => {
  mixedLoad(rustInMemoryCache, true)
})

bench.add('Rust shared cache mixed', () => {
  mixedLoad(rustSharedCache, true)
})

// bench.add('pm2-cluster-cache inmemory mixed', () => {
//   mixedLoad(clusterCache, false)
// })

await bench.run()
// await mixed_bench.run();

// console.table(read_bench.table())
console.table(bench.table())

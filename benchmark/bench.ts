import { Bench } from 'tinybench'

import { Cache } from '../index.js'
import pm2ClusterCache from 'pm2-cluster-cache'

const b = new Bench()

const nativeCache = new Map()
const rustCache = Cache.withInMemoryCache();
const clusterCache = pm2ClusterCache.init({storage: "self"});



const key = 'pepa'
const value = 'geko'.repeat(1000)

nativeCache.set(key, value)
rustCache.set(key, value, 10**6)
clusterCache.set(key, value)

b.add('Native cache', () => {
  nativeCache.get(key)
})

b.add('Rust cache', () => {
  rustCache.get(key)
})

b.add('pm2-cluster-cache inmemory', () => {
  clusterCache.get(key)
})

await b.run()

console.table(b.table())

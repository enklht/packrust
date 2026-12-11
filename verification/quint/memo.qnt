module memo {
  // Keys are node * 5 + character position. Inputs contain at most four characters.
  type Result = { tag: int, pos: int, value: int }
  type Node = { kind: int, a: int, b: int, value: int }
  type Frame = { op: int, node: int, pos: int, saved: Result }
  pure def result(t, p, v): (int,int,int) => Result = { tag: t, pos: p, value: v }
  pure val absent = result(-2, 0, 0)
  pure val marker = result(-1, 0, 0)
  pure def node(k, a, b, v): (int,int,int,int) => Node = { kind: k, a: a, b: b, value: v }
  // Alias, ordered choice, sequence/sum, character, map(raw child)+1, empty.
  pure def grammar(f): int => List[Node] =
    if (f == 0) [node(0,1,0,0), node(1,2,4,0), node(2,0,4,0), node(3,0,0,1), node(3,0,0,1)]
    else if (f == 1) [node(0,1,0,0), node(1,2,3,0), node(4,0,0,0), node(3,0,0,0)]
    else if (f == 2) [node(0,1,0,0), node(1,2,5,0), node(2,4,5,0), node(5,0,0,0), node(0,6,0,0), node(3,1,0,10), node(1,7,8,0), node(2,4,9,0), node(2,0,9,0), node(3,0,0,1)]
    else if (f == 3) [node(0,1,0,0), node(0,0,0,0), node(1,0,3,0), node(3,2,0,7)]
    else if (f == 4) [node(0,1,0,0), node(1,2,3,0), node(4,0,0,0), node(5,0,0,0)]
    else [node(0,1,0,0), node(2,2,3,0), node(6,0,0,0), node(3,0,0,1)]
  // Independent language recognizers. They do not read memoization state.
  pure def reference(f,n,chars,p): (int,int,List[int],int) => Result =
    if (f == 0 or f == 5) {
      val prefix = range(p,chars.length()).foldl({end: p, go: true}, (acc,i) =>
        if (acc.go and chars[i] == 0) {end: i+1, go: true} else { ...acc, go: false })
      if (prefix.end > p) result(1,prefix.end,prefix.end-p) else result(0,p,0)
    } else if (f == 1) {
      if (p < chars.length() and chars[p] == 0) result(1,p+1,0) else result(0,p,0)
    } else if (f == 3) {
      if (n == 2 and p < chars.length() and chars[p] == 2) result(1,p+1,7) else result(0,p,0)
    } else if (f == 4) result(1,p,0)
    else {
      // A = b (a+ b)*. B = b (a+ b)* a+.
      val scan = range(p,chars.length()).foldl({q: 0, value: 0, best: result(0,p,0)}, (acc,i) => {
        val c = chars[i]
        val q = if ((acc.q == 0 or acc.q == 2) and c == 1) 1
          else if ((acc.q == 1 or acc.q == 2) and c == 0) 2 else 3
        val v = acc.value + (if (c == 1) 10 else 1)
        {q: q, value: v, best: if ((n == 0 and q == 1) or (n == 4 and q == 2)) result(1,i+1,v) else acc.best}
      })
      scan.best
    }
  pure def agrees(a,b): (Result,Result) => bool = a.tag == b.tag and (a.tag != 1 or (a.pos == b.pos and a.value == b.value))
  pure def frame(op, n, p): (int,int,int) => Frame = { op: op, node: n, pos: p, saved: absent }
  pure def dropFirst(xs) = xs.slice(1, xs.length())
  pure def pop(xs) = xs.slice(0, xs.length()-1)
  pure def containsKey(xs,k): (List[int],int) => bool = xs.foldl(false, (found,x) => found or x == k)
  pure def key(n,p) = n*5+p
  pure val allKeys = range(0,50)
  type Observation = { results: List[Result], cache: List[Result], schedules: List[List[int]], active: List[bool], path: List[int], lr: List[int] }
  pure val emptyObs: Observation = { results: [], cache: allKeys.foldl([], (acc,_) => acc.append(absent)), schedules: allKeys.foldl([], (acc,_) => acc.append([])), active: allKeys.foldl([], (acc,_) => acc.append(false)), path: [], lr: [] }
  var fixture: int
  var input: List[int]
  var cache: List[Result]
  var schedules: List[List[int]]
  var scheduled: Set[int]
  var path: List[int]
  var lr: List[int]
  var work: List[Frame]
  var returned: Result
  var requests: List[int]
  var obs: Observation
  var ticks: int
  var growthOK: bool
  var restorationOK: bool
  var evictionOK: bool

  action setup(f, chars) = all {
    fixture' = f, input' = chars, cache' = emptyObs.cache,
    schedules' = emptyObs.schedules, scheduled' = Set(), path' = [], lr' = [],
    work' = [], returned' = absent, requests' = [], obs' = emptyObs,
    ticks' = 0, growthOK' = true, restorationOK' = true, evictionOK' = true,
  }
  action init = {
    nondet f = 0.to(5).oneOf()
    nondet len = 0.to(4).oneOf()
    nondet code = 0.to(80).oneOf()
    val chars = range(0,len).foldl([], (acc,i) => acc.append((code / (3^i)) % 3))
    setup(f, chars)
  }
  action issue(n,p) =     all {
      work.length() == 0, requests.length() < 3, obs.results.length() == requests.length(),
      work' = [frame(0,n,p)], requests' = requests.append(key(n,p)),
      ticks' = 0,
      all { fixture' = fixture, input' = input, cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, obs' = obs, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK },
    }
  action request = {
    nondet n = (if (fixture == 3) Set(0,2) else if (fixture == 2) Set(0,4) else Set(0)).oneOf()
    nondet p = 0.to(input.length()).oneOf()
    issue(n,p)
  }
  action advance = {
    val h = work.head()
    val rest = dropFirst(work)
    val k = key(h.node,h.pos)
    val g = grammar(fixture)[h.node]
    val base = cache[k]

    all {
      work.length() > 0,
      ticks' = ticks+1,
      all { fixture' = fixture, input' = input, requests' = requests, obs' = obs },
      (
        if (h.op == 0) if (base.tag == -1) {
            val suffix = path.foldl([], (acc,d) => [d].concat(acc)).foldl({stop: false, ds: []}, (acc,d) => if (acc.stop) acc else if (d == k) { ...acc, stop: true } else { ...acc, ds: acc.ds.append(d) }).ds
            all { lr' = lr.append(k), schedules' = schedules.replaceAt(k,schedules[k].concat(suffix)),
              scheduled' = scheduled.union(Set(k)), returned' = result(0,h.pos,1), work' = rest,
              all { cache' = cache, path' = path, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
          } else if (base.tag != -2) all { returned' = base, work' = rest, all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
          else all { cache' = cache, path' = path,
            work' = [frame(15,h.node,h.pos),frame(16,h.node,h.pos)].concat(rest),
            all { schedules' = schedules, scheduled' = scheduled, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 1) all {
            all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK },
            (
              if (g.kind == 0) all { work' = [frame(0,g.a,h.pos)].concat(rest), all { returned' = returned } }
              else if (g.kind == 1) all { work' = [frame(0,g.a,h.pos),frame(6,g.b,h.pos)].concat(rest), all { returned' = returned } }
              else if (g.kind == 2) all { work' = [frame(0,g.a,h.pos),frame(7,g.b,h.pos)].concat(rest), all { returned' = returned } }
              else if (g.kind == 3) all { returned' = if (h.pos < input.length() and input[h.pos] == g.a) result(1,h.pos+1,g.value) else result(0,h.pos,2), work' = rest }
              else if (g.kind == 4) all { work' = [frame(1,g.a,h.pos),frame(9,h.node,h.pos)].concat(rest), all { returned' = returned } }
              else if (g.kind == 6) all { work' = [frame(0,g.a,h.pos),frame(14,h.node,h.pos)].concat(rest), returned' = returned }
              else all { returned' = result(1,h.pos,g.value), work' = rest }
            )
          }
        else if (h.op == 2) all {
            cache' = cache.replaceAt(k,returned),
            if (lr.length() > 0 and lr[lr.length()-1] == k) {
              if (returned.tag == 0) all { path' = path, lr' = lr, work' = [frame(10,h.node,h.pos),frame(13,h.node,h.pos),frame(5,h.node,h.pos)].concat(rest) }
              else all { work' = [frame(3,h.node,h.pos)].concat(rest), all { path' = path, lr' = lr } }
            } else all { path' = pop(path), work' = rest, all { lr' = lr } },
            restorationOK' = (restorationOK and path[path.length()-1] == k),
            all { schedules' = schedules, scheduled' = scheduled, returned' = returned, growthOK' = growthOK, evictionOK' = evictionOK },
          }
        else if (h.op == 3) all { work' = [frame(10,h.node,h.pos),frame(13,h.node,h.pos),frame(1,h.node,h.pos),{ ...h, op: 4, saved: cache[k] }].concat(rest), all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 4) if (returned.tag == 1 and h.saved.pos < returned.pos) all {
            cache' = cache.replaceAt(k,returned), work' = [frame(3,h.node,h.pos)].concat(rest),
            growthOK' = (growthOK and h.saved.pos < returned.pos),
            all { schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, restorationOK' = restorationOK, evictionOK' = evictionOK },
          } else all {
            returned' = h.saved, work' = [frame(10,h.node,h.pos),frame(13,h.node,h.pos),frame(5,h.node,h.pos)].concat(rest),
            all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK },
          }
        else if (h.op == 5) all { path' = pop(path), lr' = pop(lr), work' = rest,
            restorationOK' = (restorationOK and path[path.length()-1] == k and lr[lr.length()-1] == k),
            all { cache' = cache, schedules' = schedules, scheduled' = scheduled, returned' = returned, growthOK' = growthOK, evictionOK' = evictionOK } }
        else if (h.op == 6) all { work' = if (returned.tag == 1) rest else [frame(0,h.node,h.pos),{ ...h, op: 8, saved: returned }].concat(rest), all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 7) all { work' = if (returned.tag == 0) rest else [frame(0,h.node,returned.pos),{ ...h, op: 9, saved: returned }].concat(rest), all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 8) all { returned' = if (returned.tag == 0 and h.saved.pos >= returned.pos) h.saved else returned, work' = rest, all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 9) all { returned' = if (returned.tag == 0) returned else result(1,returned.pos,returned.value + (if (h.saved.tag == -2) 1 else h.saved.value)), work' = rest, all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        // Eviction recursively descends each cloned ordered list before removal.
        else if (h.op == 10) all { work' = schedules[k].foldl([], (acc,d) => acc.concat([frame(10,d/5,d%5),frame(11,d/5,d%5)])).concat(rest), all { cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 11) all { cache' = cache.replaceAt(k,absent), work' = rest, all { schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
        else if (h.op == 13) {
          val reachable = range(0,50).foldl(schedules[k].foldl(Set(), (acc,d) => acc.union(Set(d))), (acc,_) => acc.union(acc.fold(Set(), (ds,d) => ds.union(schedules[d].foldl(Set(), (ss,x) => ss.union(Set(x)))))))
          all { evictionOK' = (evictionOK and reachable.forall(d => cache[d].tag == -2)), work' = rest,
            cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK }
        }
        else if (h.op == 14) all { returned' = if (returned.tag == 0) result(1,h.pos,0) else returned, work' = rest,
            cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK }
        // A fresh dependent invalidates inactive seeds through reverse dependency links.
        else if (h.op == 15) {
          val closure = range(0,50).foldl({keys: Set(k), stable: false}, (acc,_) => if (acc.stable) acc else {
            val expanded = allKeys.foldl(acc.keys, (found,seed) => if (not(containsKey(path,seed)) and schedules[seed].foldl(false, (found,d) => found or acc.keys.contains(d))) found.union(Set(seed)) else found)
            {keys: expanded, stable: expanded == acc.keys}
          })
          val affected = closure.keys
          val seeds = allKeys.foldl([], (acc,seed) => if (seed != k and affected.contains(seed)) acc.append(seed) else acc)
          all { work' = seeds.foldl([], (acc,seed) => acc.concat([frame(10,seed/5,seed%5),frame(11,seed/5,seed%5),frame(12,seed/5,seed%5)])).concat(rest),
            cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK }
        }
        else if (h.op == 16) all { cache' = cache.replaceAt(k,marker), path' = path.append(k),
          work' = [frame(1,h.node,h.pos),frame(2,h.node,h.pos)].concat(rest),
          schedules' = schedules, scheduled' = scheduled, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK }
        // Cleanup removes the schedule before descending, unlike eviction.
        else all { schedules' = schedules.replaceAt(k,[]), scheduled' = scheduled.exclude(Set(k)),
            work' = schedules[k].foldl([], (acc,d) => acc.append(frame(12,d/5,d%5))).concat(rest),
            all { cache' = cache, path' = path, lr' = lr, returned' = returned, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK } }
      )
    }
  }
  action complete = all {
    work.length() == 0, obs.results.length() < requests.length(),
    obs' = { results: obs.results.append(returned), cache: cache, schedules: schedules, active: allKeys.foldl([], (acc,k) => acc.append(scheduled.contains(k))), path: path, lr: lr },
    all { fixture' = fixture, input' = input, cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, work' = work, returned' = returned, requests' = requests, ticks' = ticks, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK },
  }
  action done = all {
    work.length() == 0, requests.length() == 3, obs.results.length() == 3,
    all { fixture' = fixture, input' = input, cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, work' = work, returned' = returned, requests' = requests, obs' = obs, ticks' = ticks, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK },
  }
  action step = any { request, advance, complete, done }
  invariant bounds = ticks < 2000 and work.length() < 128 and path.length() < 64 and lr.length() < 64 and schedules.indices().forall(i => schedules[i].length() < 128)
  invariant growth = growthOK
  invariant invalidation = evictionOK
  invariant restoration = restorationOK and (work.length() == 0 implies path.length() == 0)
  val recursionStackEmpty = work.length() == 0 implies lr.length() == 0
  invariant semantics = obs.results.indices().forall(i => agrees(obs.results[i],reference(fixture,requests[i]/5,input,requests[i]%5)))
  invariant positions = cache.indices().forall(i => cache[i].tag != 1 or (cache[i].pos >= 0 and cache[i].pos <= input.length()))

  action idle = all {
    work.length() == 0,
    fixture' = fixture, input' = input, cache' = cache, schedules' = schedules, scheduled' = scheduled, path' = path, lr' = lr, work' = work, returned' = returned, requests' = requests, obs' = obs, ticks' = ticks, growthOK' = growthOK, restorationOK' = restorationOK, evictionOK' = evictionOK,
  }
  action drain = any { advance, idle }
  run directTest = setup(0,[0,0,0]).then(issue(0,0)).then(300.reps(_ => drain)).then(all { idle, assert(work.length() == 0 and returned == result(1,3,3)) })
  run tieTest = setup(1,[0]).then(issue(0,0)).then(100.reps(_ => drain)).then(all { idle, assert(work.length() == 0 and returned == result(1,1,0)) })
  run indirectTest = setup(2,[1,0,0,1]).then(issue(0,0)).then(600.reps(_ => drain)).then(all { idle, assert(work.length() == 0 and returned == result(1,4,22)) })
  run failedSeedTest = setup(3,[2]).then(issue(0,0)).then(100.reps(_ => drain)).then(all { idle, assert(work.length() == 0 and returned.tag == 0 and scheduled.contains(0)) })
  run failedExtensionTest = setup(5,[0,0,0,1]).then(issue(0,0)).then(300.reps(_ => drain)).then(all { idle, assert(work.length() == 0 and returned == result(1,3,3)) })
  run nullableTest = setup(4,[]).then(issue(0,0)).then(100.reps(_ => drain)).then(all { idle, assert(work.length() == 0 and returned == result(1,0,0)) })
  run retainedContextCounterexample = setup(2,[1,0,1]).then(issue(0,0)).then(300.reps(_ => drain)).then(complete).then(issue(4,0)).then(300.reps(_ => drain)).then(all { idle, assert(returned == result(1,2,11)) })
  action fixedInit(ff,ll,cc) = {
    nondet f = Set(ff).oneOf()
    nondet len = Set(ll).oneOf()
    nondet code = Set(cc).oneOf()
    setup(f,range(0,len).foldl([], (acc,i) => acc.append((code / (3^i)) % 3)))
  }
  action directInit = fixedInit(0,3,0)
  action tieInit = fixedInit(1,1,0)
  action indirectInit = fixedInit(2,4,28)
  action failedInit = fixedInit(3,1,2)
  action nullableInit = fixedInit(4,0,0)
  action extensionInit = fixedInit(5,4,27)
  action rootRequests = {
    nondet n = Set(0).oneOf()
    nondet p = Set(0).oneOf()
    issue(n,p)
  }
  action regressionStep = any { rootRequests, advance, complete, done }
}

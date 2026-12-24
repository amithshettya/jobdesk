#let blue = rgb("#2F65CD")
#let black= rgb("#1E1E1E")

#let font = ("Satoshi",)
#let font-size = 11pt

#set page(
  width: 8.5in,
  height: auto,
  margin: (x: 5em, y: 4.2em)
)

#set text(
  font: font,
  size: font-size,
  fill: black,
  tracking: 0.01em,
  weight: "regular"
)

#set par(leading: 0.55em, justify: false)
#show link: set text(fill: black)

// Heading
#show heading.where(level: 1): it => block(width: 100%, below: 0.6em, above: 18pt)[
  #set text(size: 14pt, weight: "semibold", fill: blue, tracking: 0.03em)
  #it.body
  #v(-0.7em) //between heading and line
  #line(length: 100%, stroke: 0.07em + blue)
]

// List config
#set list(marker: ([•],), body-indent: 1.4em)
#set list(spacing: 0.5em)

#let job(company, role, dates, body) = {
  block(width: 100%, below: 1.6em)[
    #grid(
      columns: (1fr, auto, 1fr),
      align: (left, center, right),
      strong(company),
      strong(emph(role)),            // Role is explicitly Bold + Italic
      strong(dates)
    )
    #v(0em) // between company name and description
    #body
  ]
}

#let education(institution, degree, gpa, dates, body) = {
  block(width: 100%, below: 1.6em)[
    #grid(
      columns: (1fr, auto, 1fr),
      align: (left, center, right),
      strong(institution),
      strong(emph(degree)),
      [#strong(dates) #h(0.5em) #text(fill: rgb("#6B6B6B"))[•] #h(0.5em) #text(gpa)]
    )
    #if body != none [
      #v(0.1em)
      #body
    ]
  ]
}

#grid(
  columns: (1fr, 1fr, 1fr),
  align: (left + horizon, center + horizon, right + horizon),
  [
    #link("mailto:amithshettya@gmail.com")[amithshettya\@gmail.com] \
    Champaign, IL
  ],
  [
    #text(size: 23pt, weight: "regular", tracking: 0.06em)[Amith Shetty]
  ],
  [
    #link("https://linkedin.com/in/amithshettya")[linkedin.com/in/amithshettya] \
    #link("https://github.com/amithshettya")[github.com/amithshettya]
  ]
)

#v(0em)


= Work Experience

#job(
  "Cloudflare",
  "Software Engineer — Magic Transit & WAN",
  "Jan 2025 – Present",
  [
    - Scaled per-server IPsec throughput \~14x, from \~390 Mbps to 5.5 Gbps in iPerf3 benchmarks, by writing an eBPF program in C that load-balances encrypted IPsec flows across all CPU cores.
    - Enabled post-quantum key exchange on MTU-constrained links by adding IKE-level fragmentation in the Rust IKE service, so handshakes no longer fall back to IP fragmentation, which NAT drops.
    - Proposed and built a local BGP fallback in Rust that kept routing available during two regional incidents, when a degraded control-plane state service would otherwise have delayed BGP recovery.
    - Eliminated BGP prefix drift between Magic Transit's DDoS config service and Address Management by building a Go event-driven reconciliation listener with a polling fallback for missed notifications, so every customer prefix routes on its latest advertised address.
    - Cut monthly L3 support tickets 60% over six months by exposing customer-facing IKE negotiation logs from the Rust IKE service, letting customers troubleshoot tunnel setup on their own.
    - Cut CI/CD time \~3x (14.5 → 5.4 min, 242 hours saved annually) for 800+ integration tests by running them concurrently, each against an isolated Postgres template database.
  ]
)

#job(
  "AppLogic Networks",
  "Software Engineer — Simulation Tooling",
  "Sep 2020 – Jul 2023",
  [
    - Quadrupled 5G simulator control-plane message throughput to 200k messages per second (from \~50k) by re-architecting it for horizontal scaling with user-partitioned sharding, so each user's traffic is automatically assigned to a shard before it starts.
    - Raised C++ DHCP lease-query simulator throughput from 28k to 100k requests/sec by finding the bottlenecks in single-threaded response writes and shared-state locking, then adding write concurrency and a lock-free queue.
    - Added both 4G→5G and 5G→4G handover support to the C++ 4G core simulator by implementing 3GPP-compliant 5G protocol extensions, unblocking handover testing.
    - Predicted hardware requirements for ISP deployments by building a pipeline that turns KPIs and field packet captures into updated packet captures and traffic-generator configs, improving capacity-planning accuracy from 92% to 98%.
    - Kept 3,200+ test suites running on a newer TRex ASTF traffic generator by writing an adapter that translated old configs to the new API, avoiding a full test-suite rewrite.
  ]
)

= Education

#education(
  "Carnegie Mellon University",
  "Master of Software Engineering",
  "GPA: 3.92/4",
  "2024",
  [
    - *Capstone Project (Sheetz):* Led a four-person team to build a Kafka and Databricks pipeline that moved Sheetz's point-of-sale analytics from nightly batches to real-time, cutting analytics latency from 24 hours to 5 minutes at \~500 transactions/sec across 838 locations.
  ]
)

#education(
  "BMS College of Engineering",
  "BE in Electronics & Communication",
  "GPA: 9.04/10",
  "2020",
  none
)


= Technologies and Languages

- *Languages:* Go, Rust (Tokio), SQL, Python, C++, C
- *Kernel & Networking:* eBPF, BGP, IPsec/IKE, GRE, L3/L4 Routing, Linux
- *Infra & Data:* Docker, Kubernetes, SaltStack, Prometheus, Kafka, Databricks, Postgres

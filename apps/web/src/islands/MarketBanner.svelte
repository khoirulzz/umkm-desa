<script lang="ts">
  import { onMount } from 'svelte';
  import { ArrowRight, Pause, Play } from '@lucide/svelte';
  let { slides }: { slides: { title:string; label:string; href:string; image:string; tone:string }[] } = $props();
  let index = $state(0);
  let paused = $state(false);
  let hover = $state(false);
  let focused = $state(false);
  let visible = $state(false);
  let region: HTMLElement;
  let x = 0, y = 0;
  let swiped = false;
  let lastSwipe = -Infinity;
  let touchStart = 0;
  function go(to:number) { index = (to + slides.length) % slides.length; }
  onMount(() => {
    const motion = matchMedia('(prefers-reduced-motion: reduce)');
    paused = motion.matches;
    const stop = () => { if (motion.matches) paused = true; };
    motion.addEventListener('change',stop);
    const observer = new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; });
    observer.observe(region);
    return () => { motion.removeEventListener('change',stop); observer.disconnect(); };
  });
  $effect(() => {
    if (paused || hover || focused || !visible || slides.length < 2) return;
    const target = index + 1;
    const timer = setTimeout(() => { if (!document.hidden) go(target); else visible = false; }, 5200);
    return () => clearTimeout(timer);
  });
  function touch(e:TouchEvent) {
    touchStart=e.timeStamp; x=e.touches[0].clientX; y=e.touches[0].clientY; swiped=false;
  }
  function release(e:TouchEvent) {
    if (e.touches.length || e.changedTouches.length !== 1) return;
    const dx=e.changedTouches[0].clientX-x;
    if (Math.abs(dx)>35 && Math.abs(dx)>Math.abs(e.changedTouches[0].clientY-y)) {
      swiped=true;
      lastSwipe=e.timeStamp;
      go(index+(dx<0 ? 1 : -1));
    } else if (e.timeStamp-lastSwipe < 1100 && e.timeStamp-touchStart < 400 &&
      Math.hypot(dx,e.changedTouches[0].clientY-y)<10 && e.cancelable) {
      // Some mobile browsers suppress the next synthetic click after a swipe.
      e.preventDefault();
      (e.currentTarget as HTMLAnchorElement).click();
    }
  }
</script>
<svelte:document onvisibilitychange={() => { visible = !document.hidden && region.getBoundingClientRect().bottom > 0; }}/>
<section class="market-banner" aria-label="Pilihan Pasar Desa" aria-roledescription="karusel" bind:this={region}
  onpointerenter={e => hover=e.pointerType==='mouse'} onpointerleave={() => hover=false}
  onfocusin={e => focused=(e.target as Element).matches(':focus-visible')} onfocusout={() => focused=false}>
  {#each slides as slide,i}
    <a class={'banner-link '+slide.tone} class:current={index===i} href={slide.href} inert={index!==i}
      ontouchstart={touch} ontouchend={release} onclick={e=>{if(swiped){e.preventDefault();swiped=false;}}}>
      <img src={slide.image} alt="" width="480" height="480" decoding="async" />
      <div class="banner-copy">
        <span>{slide.label}</span>
        <strong>{slide.title}</strong>
        <b>Jelajahi <ArrowRight size={13} aria-hidden="true"/></b>
      </div>
    </a>
  {/each}
  {#if slides.length>1}
    <div class="banner-controls">
      {#each slides as slide,i}
        <button class:active={index===i} aria-label={'Tampilkan '+slide.title} aria-current={index===i ? 'true' : undefined} onclick={() => go(i)}><span></span></button>
      {/each}
      <button aria-label={paused ? 'Putar banner' : 'Jeda banner'} onclick={() => paused=!paused}>
        {#if paused}<Play size={13} fill="currentColor"/>{:else}<Pause size={13} fill="currentColor"/>{/if}
      </button>
    </div>
  {/if}
</section>
<style>
  .market-banner { position:relative; isolation:isolate; overflow:hidden; border-radius:14px; height:clamp(98px,28vw,146px); background:#015b48; touch-action:pan-y pinch-zoom; }
  .banner-link { --color:#00614c; --accent:#ffdb64; position:absolute; inset:0; overflow:hidden; background:var(--color); color:white; opacity:0; transition:opacity .55s; }
  .banner-link.current { opacity:1; z-index:1; }
  .banner-link.spice { --color:#9d3419; --accent:#ffda79; }
  .banner-link.coffee { --color:#4c305b; --accent:#ffd497; }
  .banner-link img { position:absolute; inset:0 0 0 auto; width:52%; height:100%; object-fit:cover; transform:scale(1.1); transition:transform 6s linear; }
  .current img { transform:scale(1); }
  .banner-link::before { content:''; position:absolute; z-index:1; inset:0; background:linear-gradient(95deg,var(--color) 47%,transparent 74%); }
  .banner-link::after { content:''; position:absolute; inset:0; z-index:1; background:url('/kawung.svg'); mask-image:linear-gradient(90deg,#000,transparent 30%,#000 48%,transparent 65%); opacity:.75; }
  .banner-copy { position:relative; z-index:2; height:100%; width:65%; display:flex; align-items:flex-start; justify-content:center; flex-direction:column; padding-left:clamp(14px,4vw,42px); }
  .banner-copy span { font-size:clamp(9px,2.6vw,12px); text-transform:uppercase; letter-spacing:.12em; color:var(--accent); font-weight:800; }
  strong { font-size:clamp(16px,5vw,34px); font-weight:800; letter-spacing:-.045em; line-height:1.2; margin:3px 0 9px; }
  b { display:flex; gap:6px; align-items:center; border-radius:20px; background:var(--accent); color:#263323; font-size:clamp(10px,2.6vw,13px); padding:4px 10px; }
  .banner-controls { position:absolute; z-index:3; right:7px; bottom:6px; display:flex; background:#14241dc9; border-radius:20px; color:white; }
  button { width:25px; height:26px; display:grid; place-items:center; }
  button span { width:6px; height:6px; background:white; opacity:.68; border-radius:6px; transition:width .2s; }
  .active span { width:16px; opacity:1; background:#ffda69; }
  :focus-visible { outline:2px solid #ffdc62; outline-offset:-3px; }
  @media(min-width:900px) {
    .banner-copy { padding-left:6%; }
    .banner-link img { width:60%; object-position:center 48%; }
    .banner-link::before { background:linear-gradient(104deg,var(--color) 40%,transparent 61%); }
    .banner-controls { right:16px; bottom:12px; }
    button { width:32px; height:32px; }
  }
  @media(prefers-reduced-motion:reduce) { .banner-link,.banner-link img,button span { transition:none; transform:none; } }
</style>

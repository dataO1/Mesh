// Runs one build of the separation engine on fixed noise, prints the time and
// writes the raw stems, to compare two builds. libstems_v1.h is in src/ of
// stems.cpp, at the commit in packaging/stems-cpp/build.sh.
//
//   g++ -O1 -std=c++17 -I<stems.cpp>/src compare-engines.cpp -ldl -o compare-engines
//   ./compare-engines <folder>/libstems.so model.gguf <seconds> out.f32 <shifts> <cancel after n polls, 0 = never> <overlap> [cpu]
#include "libstems_v1.h"
#include <dlfcn.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <chrono>
#include <vector>
static int polls=0, limit=0;
int main(int c,char**v){ 
  void*h=dlopen(v[1],RTLD_NOW); if(!h){puts(dlerror());return 1;}
  auto get=(decltype(&stems_get_api))dlsym(h,"stems_get_api"); auto a=get(1); if(!a){puts("no api");return 1;}
  stems_error_v1 e; e.size=sizeof e; a->error_init(&e);
  stems_context_config_v1 cfg; cfg.size=sizeof cfg; a->context_config_init(&cfg); cfg.model_path=v[2]; cfg.device=c>8?v[8]:""; // "" = best graphics card
  stems_context*x=nullptr; if(a->context_create(&cfg,&x,&e)){puts(e.message);return 1;}
  int n=atof(v[3])*44100; std::vector<float> s(2*n); unsigned st=1; for(auto&f:s){st=st*1664525u+1013904223u; f=(st>>8)/16777216.f-.5f;}
  stems_request_v1 r; r.size=sizeof r; a->request_init(&r); r.input.size=sizeof r.input; a->audio_view_init(&r.input);
  r.input.samples=s.data(); r.input.n_samples=n; r.input.n_channels=2; r.input.sample_rate=44100; r.shifts=atoi(v[5]); r.overlap=atof(v[7]);
  limit=atoi(v[6]); if(limit) r.should_cancel=[](void*)->int{return ++polls>=limit;};
  r.on_progress=[](void*,const stems_progress_v1*p){fprintf(stderr,"%d/%d ",p->pass,p->total);};
  stems_result_v1 o; o.size=sizeof o; a->result_init(&o);
  auto t=std::chrono::steady_clock::now(); int rc=a->separate(x,&r,&o,&e);
  printf("rc %d %s  %.1f s\n",rc,rc?e.message:"",std::chrono::duration<double>(std::chrono::steady_clock::now()-t).count());
  if(!rc){FILE*f=fopen(v[4],"wb"); fwrite(o.samples,4,(size_t)o.n_sources*o.n_channels*o.n_samples,f); fclose(f);} a->result_free(&o); a->context_destroy(x); }

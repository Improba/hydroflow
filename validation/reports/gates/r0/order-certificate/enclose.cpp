// Interval certificate of the flat, symmetric, active strip recurrence.
#include <algorithm>
#include <array>
#include <cmath>
#include <iomanip>
#include <iostream>
#include <limits>
#include <stdexcept>
#include <vector>
using namespace std;

#define require(ok) require_at((ok), __LINE__)
void require_at(bool ok,int line) {
    if (!ok) throw runtime_error("unproved interval condition at line "+to_string(line));
}

double down(double x) { return nextafter(x, -INFINITY); }
double up(double x) { return nextafter(x, INFINITY); }

struct I {
    double l, h;
    I(double a=0) : l(a), h(a) {}
    I(double a, double b) : l(a), h(b) { require(isfinite(a) && isfinite(b) && a <= b); }
    double mid() const { return (l+h)/2; }
    double mag() const { return max(abs(l),abs(h)); }
};
I box(double r) { return {-r,r}; }
I hull(I a, I b) { return {min(a.l,b.l), max(a.h,b.h)}; }
I peak(I a, I b) { return {max(a.l,b.l), max(a.h,b.h)}; }
I operator-(I a) { return {-a.h,-a.l}; }
I operator+(I a, I b) { return {down(a.l+b.l), up(a.h+b.h)}; }
I operator-(I a, I b) { return a+(-b); }
I products(double a, double b, double c, double d) {
    return {down(min({a,b,c,d})),up(max({a,b,c,d}))};
}
I operator*(I a, I b) { return products(a.l*b.l,a.h*b.l,a.l*b.h,a.h*b.h); }
I operator/(I a, I b) {
    require(b.l>0);
    return products(a.l/b.l,a.h/b.l,a.l/b.h,a.h/b.h);
}
I root(I a) { return {down(sqrt(a.l)),up(sqrt(a.h))}; }
I widen(double a) { return {down(a),up(a)}; }
I g=widen(9.81), end_time=widen(.6564282340950668);

// Analytic solution. exp(z/256) by Taylor through 20, then repeated squaring.
I depth(I x) {
    I z=-(x-7)*(x-7)/256, p=1;
    require(z.mag()<=1);
    for (int i=20;i>0;--i) p=1+z*p/i;
    p=p+box(0x1p-63); // 3/21! < 2^-63
    for (int i=0;i<8;i++) p=p*p;
    return 1+p/5;
}

struct Pair { I h,q; };
Pair average(I a, I b) {
    // Positive roots of P8, checked by signs. Differentiate by recurrence.
    static const auto rule=[] {
        array<Pair,4> out;
        int k=0;
        for (double r : {.1834346424956498,.5255324099163290,.7966664774136267,.9602898564975363}) {
            auto poly=[](I x) {
                I p=1,q=0;
                for(int j=1;j<=8;j++) {
                    I t=((2*j-1)*x*p-(j-1)*q)/j;
                    q=p;
                    p=t;
                }
                return Pair{p,8*(q-x*p)/(1-x*x)};
            };
            I x=r+box(1e-12);
            require((poly(x.l).h*poly(x.h).h).h<0);
            I d=poly(x).q;
            out[k++]={x,1/((1-x*x)*d*d)};
        }
        return out;
    }();
    require((b-a).h<=.101);
    I h=0,q=0;
    for (auto [x,w]:rule) for (int s : {-1,1}) {
        I y=depth((a+b+(b-a)*s*x)/2);
        h=h+w*y;
        q=q+w*y*2*(root(g*y)-root(g));
    }
    return {h+box(1e-14),q+box(1e-14)};
}

I foot(I x) {
    double a=x.l-4,b=x.h;
    for (int k=0;k<52;k++) {
        double y=(a+b)/2;
        I f=y+end_time*(3*root(g*depth(y))-2*root(g))-x;
        if(f.h<0) a=y;
        else if(f.l>0) b=y;
        else return y+box(up(3*f.mag()));
    }
    return {a,b};
}

I mass(I a, I b) {
    auto primitive=[](I y) { I h=depth(y); return end_time*h*root(g*h); };
    I total=primitive(b)-primitive(a);
    for(int j=0;j<4;j++)
        total=total+(b-a)/4*average(a+(b-a)*j/4,a+(b-a)*(j+1)/4).h;
    return total;
}

// Each scalar encloses its value at the centre, its full range, and
// directional derivatives along each incoming characteristic.
struct D {
    I c,v;
    array<I,4> d{};
    D(I x) : c(x),v(x) {}
    D(double x) : D(I(x)) {}
    D round() {
        require(v.mag()<63);
        c=c+box(0x1p-47);
        v=v+box(0x1p-47);
        return *this;
    }
};
D operator+(D a,D b) {
    D o(a.c+b.c);
    o.v=a.v+b.v;
    for(int j=0;j<4;j++) o.d[j]=a.d[j]+b.d[j];
    return o.round();
}
D operator-(D a,D b) {
    D o(a.c-b.c);
    o.v=a.v-b.v;
    for(int j=0;j<4;j++) o.d[j]=a.d[j]-b.d[j];
    return o.round();
}
D operator*(D a,D b) {
    D o(a.c*b.c);
    o.v=a.v*b.v;
    for(int j=0;j<4;j++) o.d[j]=a.d[j]*b.v+a.v*b.d[j];
    return o.round();
}
D operator/(D a,D b) {
    D o(a.c/b.c);
    o.v=a.v/b.v;
    for(int j=0;j<4;j++) o.d[j]=(a.d[j]-o.v*b.d[j])/b.v;
    return o.round();
}
D speed(D h) {
    D a=D(g)*h,o(root(a.c));
    o.v=root(a.v);
    for(int j=0;j<4;j++) o.d[j]=a.d[j]/(2*o.v);
    return o.round();
}
D faster(D a,D b) {
    if (a.v.l>b.v.h) return a;
    if (b.v.l>a.v.h) return b;
    D o(peak(a.c,b.c));
    o.v=peak(a.v,b.v);
    for(int j=0;j<4;j++) o.d[j]=hull(a.d[j],b.d[j]);
    return o;
}

struct Frame {
    double h,q;
    array<double,2> lambda;
    array<double,2> r{};
    Frame(double a,double b) : h(a),q(b) {
        double c=sqrt(9.81*h);
        lambda={q/h-c,q/h+c};
    }
    I project(int k, I dh, I dq) const {
        I t=lambda[1-k];
        return (k==0 ? t*dh-dq : dq-t*dh)/(I(lambda[1])-lambda[0]);
    }
    D input(bool momentum,int offset,bool mirror=false) const {
        int sign=mirror && momentum ? -1 : 1;
        D z(sign*(momentum?q:h));
        for(int k=0;k<2;k++) {
            z.d[offset+k]=I(sign*r[k])*(momentum?lambda[k]:1);
            z.v=z.v+box(z.d[offset+k].mag());
        }
        return z;
    }
};

struct Flux { D h,q; };
Flux face(const Frame &a,const Frame &b,bool left,bool right) {
    D h=a.input(false,0),q=a.input(true,0,left),H=b.input(false,2),Q=b.input(true,2,right);
    D u=q/h,U=Q/H,c=speed(h),C=speed(H);
    D p=faster(u+c,U+C),m=faster(c-u,C-U);
    require(m.v.l>0 && p.v.l>0);
    auto hll=[&](D x,D y,D f,D F) {
        D jump=y-x,mp=m*p,den=p+m,num=p*f+m*F-mp*jump;
        D out=num/den;
        // Differentiate the quotient with additive roundoff fixed.
        // Collect speed derivatives before interval evaluation.
        I raw=num.v/den.v;
        for(int j=0;j<4;j++) {
            out.d[j]=(p.d[j]*(f.v-m.v*jump.v-raw)+m.d[j]*(F.v-p.v*jump.v-raw)
                      +p.v*f.d[j]+m.v*F.d[j]-mp.v*jump.d[j])/den.v;
        }
        return out;
    };
    D f=h*u,F=H*U;
    return {hll(h,H,f,F),hll(f,F,f*u+D(g)*h*h/2,F*U+D(g)*H*H/2)};
}

Frame advance(const Frame &s,I w,Flux a,Flux b) {
    D h=D(s.h)-D(w)*(b.h-a.h),q=D(s.q)-D(w)*(b.q-a.q);
    Frame t(h.c.mid(),q.c.mid());
    for(int k=0;k<2;k++) {
        I bound=t.project(k,h.c-t.h,q.c-t.q);
        for(int j=0;j<2;j++) {
            auto add=[&](I x,I y) { bound=bound+box(t.project(k,x,y).mag()); };
            add(w*a.h.d[j],w*a.q.d[j]);
            add(-w*b.h.d[j+2],-w*b.q.d[j+2]);
            add(s.r[j]+w*(a.h.d[j+2]-b.h.d[j]),
                I(s.r[j])*s.lambda[j]+w*(a.q.d[j+2]-b.q.d[j]));
        }
        t.r[k]=bound.mag();
    }
    return t;
}

Pair certify(int n) {
    vector<Frame> s;
    I dx=I(20)/n,time=0;
    for(int i=0;i<n;i++) {
        auto [h,q]=average(i*dx,(i+1)*dx);
        // Include independent 2^-32 perturbations of initial analytic averages.
        h=h+box(0x1p-32);
        q=q+box(0x1p-32);
        Frame t(h.mid(),q.mid());
        for(int k=0;k<2;k++) t.r[k]=t.project(k,h-t.h,q-t.q).mag();
        s.push_back(t);
    }
    int steps=0;
    while(++steps<=300) {
        I ax=0,ay=0;
        for(auto &t:s) {
            I h=t.input(false,0).v,q=t.input(true,0).v,c=root(g*h),u=q/h;
            require(h.l>.9 && c.l>u.mag());
            ay=peak(ay,c);
            ax=peak(ax,peak(u,-u)+c);
        }
        I dt=widen(.9)/(ax/dx+ay/dx),remaining=end_time-time;
        bool last=dt.l>remaining.h;
        require(last || dt.h<remaining.l);
        if(last) dt=remaining;
        time=time+dt;
        vector<Frame> out;
        Flux west=face(s[0],s[0],true,false);
        for(int i=0;i<n;i++) {
            Flux east=face(s[i],s[min(i+1,n-1)],false,i+1==n);
            out.push_back(advance(s[i],dt/dx,west,east));
            west=east;
        }
        s.swap(out);
        if(last) break;
    }
    require(steps<=300);
    I total=0,flat=0,prev=foot(0);
    double gap=0,radius=0;
    for(int i=0;i<n;i++) {
        double csv;
        require(bool(cin>>csv) && isfinite(csv));
        I next=foot((i+1)*dx);
        I ref=mass(prev,next)/dx;
        prev=next;
        gap=max(gap,(ref-csv).mag());
        I h=s[i].input(false,0).v;
        radius=max(radius,(h-s[i].h).mag());
        I target=hull(ref,widen(csv));
        I diff=h-target,defect=1-target;
        flat=flat+peak(defect,-defect)*dx;
        total=total+peak(diff,-diff)*dx;
    }
    require(total.l>0 && flat.l>0);
    cout<<n<<" "<<steps<<" "<<radius<<" "<<gap<<" "<<total.l<<" "<<total.h<<"\n";
    return {total,flat};
}

bool passes(I a,I b) {
    I ratio=a/b;
    return (ratio*ratio*ratio*ratio*ratio).l>=16;
}
int main() {
    static_assert(numeric_limits<double>::is_iec559 && numeric_limits<double>::digits==53);
    require(!passes(1,1) && !passes(I(1.7,1.8),1) && passes(2,1));
    cout<<setprecision(17)<<"N steps max_depth_radius max_csv_gap E_low E_high"<<endl;
    Pair a=certify(200),b=certify(400),c=certify(800);
    for(auto [x,y]:{pair{a,b},pair{b,c}}) {
        require(passes(x.h,y.h));
        I broken=x.q/y.q;
        require((broken*broken*broken*broken*broken).h<16);
        cout<<"constant-depth control ratio upper bound "<<broken.h<<endl;
        cout<<"certified ratio lower bound "<<(x.h/y.h).l<<endl;
    }
}

// Appended to the verified active-strip primitives by replay.py.
const I hl=widen(.005), hr=widen(.001), sl=root(g*hl), sr=root(g*hr);

I stoker_speed() {
    // Strict monotonicity of the unsigned shock matching condition.
    auto residual=[](I c) {
        I h=c*c/g;
        return (h-hr)*root(g*(h+hr)/(2*h*hr))-2*(sl-c);
    };
    double a=sr.h,b=sl.l;
    require(residual(a).h<0 && residual(b).l>0);
    for(int k=0;k<52;k++) {
        double y=(a+b)/2;
        I r=residual(y);
        if(r.h<0) a=y;
        else if(r.l>0) b=y;
        else break;
    }
    return {a,b};
}

I exact_average(I left,I dx) {
    static const I c=stoker_speed(),hm=c*c/g;
    static const I a=5-6*sl,b=5+6*(2*sl-3*c),d=5+12*hm*(sl-c)/(hm-hr);
    require(0<a.l && a.h<b.l && b.h<d.l && d.h<10);
    // Clip each interface to the cell. The fan depth is quadratic.
    I right=left+dx;
    auto clip=[&](I x){return -peak(-right,-peak(left,x));};
    I l=clip(a),r=clip(b),s=clip(d);
    I u=2*sl-(l-5)/6,v=2*sl-(r-5)/6;
    return ((l-left)*hl+(r-l)*(u*u+u*v+v*v)/(27*g)+(s-r)*hm+(right-s)*hr)/dx;
}

Frame still(I h) {
    Frame t(h.mid(),0);
    for(int k=0;k<2;k++) t.r[k]=t.project(k,h-t.h,0).mag();
    return t;
}

struct Result { I target,control; };

Result certify(int n) {
    vector<Frame> s(n,still(hr));
    fill(s.begin(),s.begin()+n/2,still(hl));
    I dx=I(10)/n,time=0;
    int steps=0;
    double floor=1,cap=0;
    while(true) {
        // Constant exterior states until reached by the one-cell stencil.
        int l=n/2-steps-1,r=n/2+steps;
        require(l>0 && r<n-1);
        I ax=0,ay=0;
        for(int i=l;i<=r;i++) {
            auto &t=s[i];
            I h=t.input(false,0).v,q=t.input(true,0).v,c=root(g*h),u=q/h;
            require(h.l>1e-6 && c.l>u.mag());
            floor=min(floor,h.l);
            cap=max(cap,(u/c).mag());
            ay=peak(ay,c);
            ax=peak(ax,peak(u,-u)+c);
        }
        I dt=widen(.9)/(ax/dx+ay/dx),remaining=6-time;
        bool last=dt.l>remaining.h;
        require(last || dt.h<remaining.l);
        if(last) dt=remaining;
        time=time+dt;
        Flux west=face(s[l-1],s[l],false,false);
        for(int i=l;i<=r;i++) {
            Flux east=face(s[i],s[i+1],false,false);
            s[i]=advance(s[i],dt/dx,west,east);
            west=east;
        }
        steps++;
        if(last) break;
    }
    I total=0,control=0;
    double gap=0,radius=0;
    for(int i=0;i<n;i++) {
        double csv;
        require(bool(cin>>csv) && isfinite(csv));
        I ref=exact_average(i*dx,dx);
        gap=max(gap,(ref-csv).mag());
        I h=s[i].input(false,0).v;
        radius=max(radius,(h-s[i].h).mag());
        floor=min(floor,h.l);
        cap=max(cap,(s[i].input(true,0).v/h/root(g*h)).mag());
        I target=hull(ref,widen(csv));
        I diff=h-target,defect=(i<n/2?hl:hr)-target;
        control=control+peak(defect,-defect)*dx;
        total=total+peak(diff,-diff)*dx;
    }
    require(total.l>0 && control.l>0 && floor>1e-6 && cap<1);
    cout<<n<<" "<<steps<<" "<<floor<<" "<<cap<<" "<<radius<<" "<<gap<<" "<<total.l<<" "<<total.h<<endl;
    return {total,control};
}

// Dyadic bracketing of log2(r) through repeated square roots.
I slope(I r) {
    require(r.l>1 && r.h<2);
    I a=1,b=2;
    double l=0,h=1;
    for(int k=0;k<30;k++) {
        I mid=root(a*b);
        if(r.l>mid.h) {
            a=mid;
            l=(l+h)/2;
        } else if(r.h<mid.l) {
            b=mid;
            h=(l+h)/2;
        } else break;
    }
    return {l,h};
}

int main() {
    static_assert(numeric_limits<double>::is_iec559 && numeric_limits<double>::digits==53);
    cout<<setprecision(17)<<"N steps depth_floor Fr_cap max_depth_radius max_csv_gap E_low E_high"<<endl;
    auto prev=certify(200);
    for(int n:{400,800,1600,3200}) {
        auto cur=certify(n);
        I ratio=prev.target/cur.target,broken=prev.control/cur.control;
        I order=slope(ratio);
        require(broken.h<ratio.l && order.l>0);
        cout<<"ratio "<<ratio.l<<" "<<ratio.h<<" order "<<order.l<<" "<<order.h
            <<" frozen_initial_ratio_upper "<<broken.h<<endl;
        prev=cur;
    }
}

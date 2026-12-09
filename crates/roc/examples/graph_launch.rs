use roc::{
    hip::{
        device::Device,
        graph::{Graph, GraphInstantiateFlags, KernelParams},
        module::LaunchConfig,
        stream::{HipStream, StreamKind},
    },
    hiprtc::{CompileOptions, Hsaco},
};

const SRC: &str = r#"
extern "C" __global__
void vec_add(float* out, const float* a, const float* b, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) out[i] += a[i] + b[i];
}
"#;

const LEN: usize = 1024;

const A_VAL: f32 = 3.0;
const B_VAL: f32 = 2.0;

fn main() {
    let dev = Device::current().unwrap();
    let arch = dev.gfx_version().unwrap();

    let opts = CompileOptions {
        opt_level: Some(3),
        fast_math: Some(true),
        name: Some(c"vec_add"),
        defines: &[],
        include_paths: &[],
        arch,
        options: &[],
    };

    let func = {
        let hsaco = Hsaco::compile(SRC, &opts).unwrap();
        let module = hsaco.load().unwrap();
        module.get_func_c(c"vec_add").unwrap()
    };

    let stream = HipStream::create(StreamKind::Default).unwrap();

    let mut out = stream.alloc_unified_zeroed::<f32>(LEN, true).unwrap();
    let mut a = stream.alloc(LEN).unwrap();
    let mut b = stream.alloc(LEN).unwrap();

    let a_host = stream.map_slice(&[A_VAL; LEN]).unwrap();
    let b_host = stream.map_slice(&[B_VAL; LEN]).unwrap();

    a.copy_from_async(&a_host, 0, 0, LEN).unwrap();
    b.copy_from_async(&b_host, 0, 0, LEN).unwrap();

    let mut n = LEN as i32;

    let mut args = [
        (&raw mut out).cast(),
        (&raw mut a).cast(),
        (&raw mut b).cast(),
        (&raw mut n).cast(),
    ];

    let conf = LaunchConfig {
        grid: [LEN.div_ceil(128) as u32, 1, 1],
        block: [128, 1, 1],
        shmem: 0,
    };

    let params = KernelParams::new(&func, &mut args, conf);

    let mut graph = Graph::create(GraphInstantiateFlags::empty()).unwrap();

    let mut prev_nodes = Vec::with_capacity(10);

    for _ in 0..10 {
        let node = graph.add_kernel_node(&prev_nodes, &params).unwrap();
        prev_nodes.push(node);
    }

    let exec = graph.init(GraphInstantiateFlags::empty()).unwrap();

    unsafe {
        exec.upload(&stream).unwrap();
        stream.launch_graph(&exec).unwrap();
    }

    stream.sync().unwrap();

    for val in out.as_slice() {
        assert_eq!(*val, 10.0 * (A_VAL + B_VAL));
    }
}

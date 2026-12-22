#include "Halide.h"

class AddOffset : public Halide::Generator<AddOffset> {
public:
    Input<Buffer<uint16_t, 2>> input{"input"};
    Input<uint16_t> offset{"offset"};
    Output<Buffer<uint16_t, 2>> output{"output"};

    void generate() {
        Halide::Var x, y;
        output(x, y) = Halide::saturating_add(input(x, y), offset);
        output.vectorize(x, natural_vector_size<uint16_t>(), Halide::TailStrategy::GuardWithIf);
    }
};

HALIDE_REGISTER_GENERATOR(AddOffset, add_offset)

using Xunit;
using Interop = My.Company.Interop;

public class TestFnPtr
{
    [Fact]
    public void fnptr_primitive_bool()
    {
        var result = Interop.fnptr_primitive_bool((number, flag) => number == 42 && !flag);
        Assert.True(result.Is);
    }

    [Fact]
    public void fnptr_bool()
    {
        var result = Interop.fnptr_bool(value => value == 0 ? (byte)1 : (byte)0);
        Assert.True(result.Is);
    }

    [Fact]
    public void noncanonical_ffi_bool_becomes_false_for_primitive_bool()
    {
        var strange = Interop.fnptr_bool(_ => 255);
        Assert.False(strange.Is);
        Assert.True(Interop.primitive_bool(strange).Is);
    }

    [Fact]
    public void fnptr_1()
    {
        var result = Interop.fnptr_1(x =>
        {
            Assert.Equal(42, x);
            return 43;
        }, 42);

        Assert.Equal(43, result);
    }

    // [Fact]
    // public void callback_marshalled()
    // {
    //     Interop.fnptr_2((x) =>
    //     {
    //         Assert.Equal("test", x.str);
    //     }, new CharArray
    //     {
    //         str = "test",
    //         str_2 = ""
    //     });
    // }
}

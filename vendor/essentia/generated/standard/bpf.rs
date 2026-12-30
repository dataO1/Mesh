/// This algorithm implements a break point function which linearly interpolates
/// between discrete xy-coordinates to construct a continuous function.
///
/// Exceptions are thrown when the size the vectors specified in parameters is
/// not equal and at least they contain two elements. Also if the parameter vector
/// for x-coordinates is not sorted ascendantly. A break point function cannot
/// interpolate outside the range specified in parameter "xPoints". In that case an
/// exception is thrown.
///
/// References:
///   [1] Linear interpolation - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Linear_interpolation
#[allow(dead_code)]
pub struct Bpf<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Bpf<'a, crate::Initialized> {
    /// Sets the `yPoints` parameter.
    ///
    /// the y-coordinates of the points forming the break-point function
    pub fn y_points(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("yPoints", value)?;
        Ok(self)
    }
    /// Sets the `xPoints` parameter.
    ///
    /// the x-coordinates of the points forming the break-point function (the points
    /// must be arranged in ascending order and cannot contain duplicates)
    pub fn x_points(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("xPoints", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Bpf<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Bpf {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Bpf<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `x`: the input coordinate (x-axis)
    pub fn compute(
        &mut self,
        x: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<BpfResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("x", x)?;
        Ok(BpfResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Bpf<'a, crate::Initialized> {
    type Output = Bpf<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BPF")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BpfResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BpfResult<'algorithm, 'result> {
    /// Get the `y` output from the computation result.
    ///
    /// # Description
    ///
    /// the output coordinate (y-axis)
    pub fn y(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("y")?)
    }
}

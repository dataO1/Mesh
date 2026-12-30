/// Evaluates a piecewise spline of type b, beta or quadratic.
/// The input value, i.e. the point at which the spline is to be evaluated typically
/// should be between xPoins[0] and xPoinst[size-1]. If the value lies outside this
/// range, extrapolation is used.
/// Regarding spline types:
///   - B: evaluates a cubic B spline approximant.
///   - Beta: evaluates a cubic beta spline approximant. For beta splines parameters
/// 'beta1' and 'beta2' can be supplied. For no bias set beta1 to 1 and for no
/// tension set beta2 to 0. Note that if beta1=1 and beta2=0, the cubic beta becomes
/// a cubic B spline. On the other hand if beta1=1 and beta2 is large the beta
/// spline turns into a linear spline.
///   - Quadratic: evaluates a piecewise quadratic spline at a point. Note that size
/// of input must be odd.
///
/// References:
///   [1] Spline interpolation - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Spline_interpolation
#[allow(dead_code)]
pub struct Spline<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Spline<'a, crate::Initialized> {
    /// Sets the `xPoints` parameter.
    ///
    /// the x-coordinates where data is specified (the points must be arranged in
    /// ascending order and cannot contain duplicates)
    pub fn x_points(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("xPoints", value)?;
        Ok(self)
    }
    /// Sets the `beta2` parameter.
    ///
    /// the tension parameter
    pub fn beta_2(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beta2", value)?;
        Ok(self)
    }
    /// Sets the `yPoints` parameter.
    ///
    /// the y-coordinates to be interpolated (i.e. the known data)
    pub fn y_points(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("yPoints", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// the type of spline to be computed
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Sets the `beta1` parameter.
    ///
    /// the skew or bias parameter (only available for type beta)
    pub fn beta_1(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beta1", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Spline<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Spline {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Spline<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `x`: the input coordinate (x-axis)
    pub fn compute(
        &mut self,
        x: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<SplineResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("x", x)?;
        Ok(SplineResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Spline<'a, crate::Initialized> {
    type Output = Spline<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Spline")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SplineResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SplineResult<'algorithm, 'result> {
    /// Get the `y` output from the computation result.
    ///
    /// # Description
    ///
    /// the value of the spline at x
    pub fn y(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("y")?)
    }
}

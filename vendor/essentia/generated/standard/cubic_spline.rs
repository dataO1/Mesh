/// Computes the second derivatives of a piecewise cubic spline.
/// The input value, i.e. the point at which the spline is to be evaluated typically
/// should be between xPoints[0] and xPoints[size-1]. If the value lies outside this
/// range, extrapolation is used.
/// Regarding [left/right] boundary condition flag parameters:
///   - 0: the cubic spline should be a quadratic over the first interval
///   - 1: the first derivative at the [left/right] endpoint should be [left/
/// right]BoundaryFlag
///   - 2: the second derivative at the [left/right] endpoint should be [left/
/// right]BoundaryFlag
/// References:
///   [1] Spline interpolation - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Spline_interpolation
#[allow(dead_code)]
pub struct CubicSpline<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> CubicSpline<'a, crate::Initialized> {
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
    /// Sets the `leftBoundaryFlag` parameter.
    ///
    /// type of boundary condition for the left boundary
    pub fn left_boundary_flag(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("leftBoundaryFlag", value)?;
        Ok(self)
    }
    /// Sets the `rightBoundaryFlag` parameter.
    ///
    /// type of boundary condition for the right boundary
    pub fn right_boundary_flag(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rightBoundaryFlag", value)?;
        Ok(self)
    }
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
    /// Sets the `leftBoundaryValue` parameter.
    ///
    /// the value to be used in the left boundary, when leftBoundaryFlag is 1 or 2
    pub fn left_boundary_value(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("leftBoundaryValue", value)?;
        Ok(self)
    }
    /// Sets the `rightBoundaryValue` parameter.
    ///
    /// the value to be used in the right boundary, when rightBoundaryFlag is 1 or 2
    pub fn right_boundary_value(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rightBoundaryValue", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        CubicSpline<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(CubicSpline {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> CubicSpline<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `x`: the input coordinate (x-axis)
    pub fn compute(
        &mut self,
        x: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<CubicSplineResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("x", x)?;
        Ok(CubicSplineResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for CubicSpline<'a, crate::Initialized> {
    type Output = CubicSpline<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("CubicSpline")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CubicSplineResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CubicSplineResult<'algorithm, 'result> {
    /// Get the `ddy` output from the computation result.
    ///
    /// # Description
    ///
    /// the second derivative of the spline at x
    pub fn ddy(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ddy")?)
    }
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
    /// Get the `dy` output from the computation result.
    ///
    /// # Description
    ///
    /// the first derivative of the spline at x
    pub fn dy(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("dy")?)
    }
}

package com.eduinsight.dto;

import jakarta.validation.constraints.DecimalMin;
import jakarta.validation.constraints.NotNull;
import lombok.Data;

import java.math.BigDecimal;

@Data
public class ScoreItemRequest {
    @NotNull(message = "题目 ID 不能为空")
    private Long questionId;
    @NotNull(message = "得分不能为空")
    @DecimalMin(value = "0.0", message = "得分不能小于 0")
    private BigDecimal score;
}
